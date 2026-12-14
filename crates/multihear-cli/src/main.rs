// MultiHear-authored portions: GPL-3.0-only with the permission in LICENSE-EXCEPTION.md.
#[cfg(windows)]
fn main() -> std::process::ExitCode {
    use multihear_audio::{AudioSession, ConnectionState, Source};
    use std::{error::Error, io, process::ExitCode, sync::mpsc, time::Duration};

    fn list(sources: &[Source]) {
        if sources.is_empty() {
            println!(
                "Windows reported no compatible Bluetooth audio sources. Pair a phone or tablet in Windows Settings and try again."
            );
        }
        for (index, source) in sources.iter().enumerate() {
            println!("{}. {}", index + 1, source.name);
        }
    }

    fn run() -> Result<(), Box<dyn Error>> {
        let args: Vec<_> = std::env::args().skip(1).collect();
        if args.is_empty() || matches!(args.as_slice(), [cmd] if cmd == "--help" || cmd == "-h") {
            println!(
                "MultiHear {}\n\n  multihear probe                Check the receiver API and default output\n  multihear list                 List compatible sources\n  multihear outputs              List active Windows render endpoints\n  multihear inputs               List active Windows capture endpoints\n  multihear input-test           Explicit 10-second local microphone level test\n  multihear telephony-probe      Check phone transport visibility and registration\n  multihear connect              Hold a direct connection until Enter\n  multihear agent-status         Check the running desktop agent\n  multihear agent-connect N      Connect source N through the agent\n  multihear agent-disconnect     Disconnect all agent connections",
                env!("CARGO_PKG_VERSION")
            );
            return Ok(());
        }
        if args[0].starts_with("agent-") {
            return agent_command(&args);
        }
        let [command] = args.as_slice() else {
            return Err("Expected one command. Run multihear --help.".into());
        };
        let session = AudioSession::initialize()?;
        match command.as_str() {
            "probe" => {
                let sources = session.sources();
                let output = session.default_output();
                match &sources {
                    Ok(sources) => println!(
                        "Windows receiver API responded. Compatible sources: {}",
                        sources.len()
                    ),
                    Err(error) => eprintln!("Receiver probe failed: {error}"),
                }
                match &output {
                    Ok(Some(output)) => println!("Windows default output: {output}"),
                    Ok(None) => println!("Windows reports no default output."),
                    Err(error) => eprintln!("Output probe failed: {error}"),
                }
                if sources.is_err() || output.is_err() {
                    return Err("One or more native checks failed.".into());
                }
            }
            "list" => list(&session.sources()?),
            "outputs" => {
                let inventory = session.output_inventory()?;
                for endpoint in inventory.endpoints? {
                    let current = inventory
                        .default
                        .as_ref()
                        .is_some_and(|active| active.id == endpoint.id);
                    println!(
                        "{}{}",
                        endpoint.name,
                        if current { " (Windows default)" } else { "" }
                    );
                }
            }
            "output-signal" => {
                let (endpoint, peak) = session.output_signal(None)?;
                println!(
                    "Windows default output aggregate signal: {}; peak {peak:.4}. This does not identify Bluetooth audio.",
                    endpoint.name
                );
            }
            "inputs" => {
                let inventory = session.capture_inventory()?;
                for endpoint in inventory.endpoints? {
                    let current = inventory
                        .default
                        .as_ref()
                        .is_some_and(|active| active.id == endpoint.id);
                    println!(
                        "{}{}",
                        endpoint.name,
                        if current {
                            " (Windows communications default)"
                        } else {
                            ""
                        }
                    );
                }
            }
            "input-test" => {
                use std::sync::atomic::AtomicBool;
                let mut samples = 0;
                let mut maximum: f32 = 0.0;
                println!(
                    "Explicit local microphone test: 10 seconds, no recording or transmission."
                );
                session.test_microphone(
                    None,
                    &AtomicBool::new(false),
                    &AtomicBool::new(false),
                    |level| {
                        samples += 1;
                        maximum = maximum.max(level);
                    },
                )?;
                println!("Local capture completed: {samples} level samples; peak {maximum:.4}.");
            }
            "telephony-probe" => {
                let probe = session.telephony_probe()?;
                println!("Package identity query: {}", probe.package_query_code);
                println!(
                    "Windows PhoneCallManager active call: {:?}",
                    probe.windows_call_active
                );
                match session.communications_defaults() {
                    Ok([output, input]) => {
                        println!(
                            "Windows communications output: {}",
                            output.as_deref().unwrap_or("none")
                        );
                        println!(
                            "Windows communications microphone: {}",
                            input.as_deref().unwrap_or("none")
                        );
                    }
                    Err(error) => println!("Communications endpoints unavailable: {error}"),
                }
                println!(
                    "Phone transport API available: {}",
                    probe.transport_api_present
                );
                println!("Bluetooth transports: {}", probe.bluetooth_transports.len());
                for transport in &probe.bluetooth_transports {
                    println!(
                        "Registered: {:?}; audio routing status: {:?}",
                        transport.registration, transport.audio_routing_status
                    );
                }
            }
            "connect" => {
                let sources = session.sources()?;
                list(&sources);
                if sources.is_empty() {
                    return Err("No available source to connect.".into());
                }
                println!("Enter a source number, or press Enter to cancel.");
                let mut input = String::new();
                io::stdin().read_line(&mut input)?;
                if input.trim().is_empty() {
                    return Ok(());
                }
                let source = input
                    .trim()
                    .parse::<usize>()
                    .ok()
                    .and_then(|number| number.checked_sub(1))
                    .and_then(|index| sources.get(index))
                    .ok_or("Choose one of the displayed source numbers.")?;
                println!(
                    "Opening the Windows playback connection for {}. Start media on the device and select this PC as its output if prompted.",
                    source.name
                );
                let (opened, opened_event) = mpsc::sync_channel(1);
                let connection = session.connect(source, move |state| match state {
                    ConnectionState::Opened => {
                        let _ = opened.try_send(());
                        println!("Windows state event: open.");
                    }
                    ConnectionState::Closed => println!("Windows state event: closed."),
                    _ => println!("Windows state event: unknown ({}).", state.0),
                })?;
                if connection.state()? != ConnectionState::Opened {
                    println!(
                        "The open request succeeded. Waiting up to 10 seconds for Windows to report an open connection…"
                    );
                    let _ = opened_event.recv_timeout(Duration::from_secs(10));
                    if connection.state()? != ConnectionState::Opened {
                        return Err(
                            "Windows accepted the request but the connection did not remain open."
                                .into(),
                        );
                    }
                }
                println!(
                    "Windows reports the connection is open. Play media on the source to test audio. Press Enter to release."
                );
                input.clear();
                io::stdin().read_line(&mut input)?;
                connection.close()?;
                println!("Playback connection released.");
            }
            _ => return Err("Unknown command. Run multihear --help.".into()),
        }
        Ok(())
    }

    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("MultiHear: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(windows)]
fn agent_command(args: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    use multihear_core::Action;
    use multihear_ipc::{Endpoint, Request, Response};

    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?
        .block_on(async {
            let endpoint = Endpoint::current()?;
            let request = Request::Snapshot {
                epoch: String::new(),
                revision: 0,
            };
            let snapshot = || endpoint.request(&request);
            match args {
                [cmd] if cmd == "agent-disconnect" => {
                    if let Response::Error { error } = endpoint
                        .request(&Request::Action {
                            action: Action::DisconnectAll,
                        })
                        .await?
                    {
                        return Err(error.stage.into());
                    }
                }
                [cmd] if cmd == "agent-status" => {
                    if let Response::Snapshot { snapshot } = snapshot().await? {
                        println!(
                            "Connected: {} | Default output: {}",
                            snapshot.connected,
                            snapshot.output.as_deref().unwrap_or("unavailable")
                        );
                        for (index, device) in snapshot.devices.iter().enumerate() {
                            println!("{}. {} ({:?})", index + 1, device.name, device.state);
                        }
                    } else {
                        return Err("Agent did not return a snapshot.".into());
                    }
                }
                [cmd, index] if cmd == "agent-connect" => {
                    let index = index
                        .parse::<usize>()?
                        .checked_sub(1)
                        .ok_or("Choose a valid source number.")?;
                    let Response::Snapshot { snapshot } = snapshot().await? else {
                        return Err("Agent did not return a snapshot.".into());
                    };
                    let device = snapshot
                        .devices
                        .get(index)
                        .ok_or("Choose a valid source number.")?;
                    if let Response::Error { error } = endpoint
                        .request(&Request::Action {
                            action: Action::Connect {
                                id: device.id.clone(),
                            },
                        })
                        .await?
                    {
                        return Err(error.stage.into());
                    }
                    println!("Connection requested. Use agent-status to check the Windows state.");
                }
                _ => return Err("Unknown agent command. Run multihear --help.".into()),
            }
            Ok(())
        })
}

#[cfg(not(windows))]
fn main() -> std::process::ExitCode {
    eprintln!("MultiHear requires Windows 10 version 2004 or later.");
    std::process::ExitCode::FAILURE
}
