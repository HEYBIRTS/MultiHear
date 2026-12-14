// MultiHear-authored portions: GPL-3.0-only with the permission in LICENSE-EXCEPTION.md.
#![cfg(windows)]

use multihear_core::Manager;
use multihear_ipc::{Endpoint, Request, Response, read_request, write_response};
use std::{io, sync::Arc, time::Duration};
use tokio::{
    net::windows::named_pipe::NamedPipeServer,
    sync::{Semaphore, mpsc},
};

pub fn run() -> io::Result<()> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?
        .block_on(serve())
}

async fn serve() -> io::Result<()> {
    let endpoint = Endpoint::current()?;
    let mut listener = endpoint.listen(true)?;
    let manager = Manager::start()?;
    let (stop, mut shutdown) = mpsc::channel::<NamedPipeServer>(1);
    let clients = Arc::new(Semaphore::new(12));
    let subscribers = Arc::new(Semaphore::new(8));
    let mut tasks = tokio::task::JoinSet::new();
    let mut shutdown_socket = loop {
        while tasks.try_join_next().is_some() {}
        tokio::select! {
            biased;
            socket = shutdown.recv() => break socket,
            connected = listener.connect() => {
                if let Err(error) = connected {
                    if matches!(error.raw_os_error(), Some(232 | 233)) {
                        #[cfg(debug_assertions)]
                        eprintln!("IPC listener peer closed before accept");
                        listener = endpoint.listen(false)?;
                        continue;
                    }
                    return Err(error);
                }
                let mut socket = std::mem::replace(&mut listener, endpoint.listen(false)?);
                if let Err(_error) = endpoint.check_client_session(&socket) {
                    #[cfg(debug_assertions)]
                    eprintln!("IPC client session refused: {:?}", _error.kind());
                    continue;
                }
                let Ok(permit) = clients.clone().try_acquire_owned() else {
                    #[cfg(debug_assertions)]
                    eprintln!("IPC client limit reached");
                    continue;
                };
                let manager = manager.clone();
                let stop = stop.clone();
                let subscribers = subscribers.clone();
                tasks.spawn(async move {
                    let _permit = permit;
                    let request = match tokio::time::timeout(Duration::from_secs(2), read_request(&mut socket)).await {
                        Ok(Ok(request)) => request,
                        _result => {
                            #[cfg(debug_assertions)]
                            eprintln!("IPC request refused: {}", match _result {
                                Ok(Err(error)) => format!("{:?}", error.kind()),
                                _ => "timeout".into(),
                            });
                            return;
                        }
                    };
                    #[cfg(debug_assertions)]
                    eprintln!("IPC {} received", match &request {
                        Request::Snapshot { .. } => "snapshot",
                        Request::Action { .. } => "action",
                        Request::Shutdown => "shutdown",
                        Request::ShutdownIfIdle => "shutdown-if-idle",
                    });
                    let response = match request {
                        Request::Snapshot { epoch, revision } => {
                            let mut updates = manager.subscribe();
                            let matches = {
                                let snapshot = updates.borrow_and_update();
                                !epoch.is_empty() && snapshot.epoch == epoch && snapshot.revision == revision
                            };
                            if matches {
                                if let Ok(_subscription) = subscribers.try_acquire_owned() {
                                    let _ = tokio::time::timeout(Duration::from_secs(18), updates.changed()).await;
                                } else {
                                    // Avoid a tight retry loop in clients when subscription capacity is full.
                                    tokio::time::sleep(Duration::from_millis(550)).await;
                                }
                            }
                            let snapshot = updates.borrow().clone();
                            Response::Snapshot { snapshot: Box::new(snapshot) }
                        },
                        Request::Action { action } => match manager.action(action).await {
                            Ok(()) => Response::Accepted,
                            Err(error) => Response::Error { error },
                        },
                        Request::Shutdown => {
                            let _ = stop.try_send(socket);
                            return;
                        }
                        Request::ShutdownIfIdle => match manager.shutdown_if_idle().await {
                            Ok(true) => {
                                let _ = stop.try_send(socket);
                                return;
                            }
                            Ok(false) => Response::Error { error: multihear_core::Failure::stage("updateAudioBusy") },
                            Err(error) => Response::Error { error },
                        },
                    };
                    let _result = tokio::time::timeout(Duration::from_secs(2), write_response(&mut socket, &response)).await;
                    #[cfg(debug_assertions)]
                    if !matches!(_result, Ok(Ok(()))) { eprintln!("IPC response write failed"); }
                });
            }
        }
    };
    drop(listener);
    tasks.shutdown().await;
    manager.shutdown().await;
    if let Some(socket) = &mut shutdown_socket {
        let _ = tokio::time::timeout(
            Duration::from_secs(2),
            write_response(socket, &Response::Accepted),
        )
        .await;
    }
    Ok(())
}
