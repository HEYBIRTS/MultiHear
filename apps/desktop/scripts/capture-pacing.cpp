// MultiHear-authored portions: GPL-3.0-only with the permission in LICENSE-EXCEPTION.md.
#include <windows.h>
#include <d3d11.h>
#include <windows.graphics.capture.interop.h>
#include <windows.graphics.directx.direct3d11.interop.h>
#include <winrt/Windows.Foundation.h>
#include <winrt/Windows.Graphics.Capture.h>
#include <winrt/Windows.Graphics.DirectX.h>
#include <winrt/Windows.Graphics.DirectX.Direct3D11.h>

#include <chrono>
#include <iostream>
#include <memory>
#include <mutex>
#include <thread>
#include <vector>

using namespace winrt;
using namespace winrt::Windows::Graphics::Capture;
using namespace winrt::Windows::Graphics::DirectX;
using namespace winrt::Windows::Graphics::DirectX::Direct3D11;

struct FrameTimes {
    std::mutex mutex;
    std::vector<std::pair<int64_t, bool>> samples;
};

int wmain(int argc, wchar_t** argv) {
    if (argc != 3) return 2;
    try {
        init_apartment();
        if (!GraphicsCaptureSession::IsSupported()) return 3;

        const auto window = reinterpret_cast<HWND>(std::stoull(argv[1]));
        const auto duration = std::chrono::seconds(std::stoi(argv[2]));
        const auto factory = get_activation_factory<GraphicsCaptureItem, IGraphicsCaptureItemInterop>();
        GraphicsCaptureItem item{nullptr};
        const GUID itemId = guid_of<GraphicsCaptureItem>();
        check_hresult(factory->CreateForWindow(window, itemId, put_abi(item)));

        com_ptr<ID3D11Device> d3d;
        check_hresult(D3D11CreateDevice(nullptr, D3D_DRIVER_TYPE_HARDWARE, nullptr,
            D3D11_CREATE_DEVICE_BGRA_SUPPORT, nullptr, 0, D3D11_SDK_VERSION,
            d3d.put(), nullptr, nullptr));
        com_ptr<::IInspectable> inspectable;
        check_hresult(CreateDirect3D11DeviceFromDXGIDevice(d3d.as<IDXGIDevice>().get(), inspectable.put()));
        const auto pool = Direct3D11CaptureFramePool::CreateFreeThreaded(
            inspectable.as<IDirect3DDevice>(), DirectXPixelFormat::B8G8R8A8UIntNormalized, 2, item.Size());
        const auto session = pool.CreateCaptureSession(item);
        session.IsCursorCaptureEnabled(false);

        const auto times = std::make_shared<FrameTimes>();
        auto subscription = pool.FrameArrived(auto_revoke, [times, window](const auto& source, const auto&) {
            if (const auto frame = source.TryGetNextFrame()) {
                std::lock_guard lock(times->mutex);
                times->samples.emplace_back(frame.SystemRelativeTime().count(), GetForegroundWindow() == window);
            }
        });
        session.StartCapture();
        std::this_thread::sleep_for(duration);
        subscription.revoke();
        session.Close();
        pool.Close();

        std::lock_guard lock(times->mutex);
        std::cout << "CompositorTime100ns,Foreground\n";
        for (const auto& [timestamp, foreground] : times->samples) {
            std::cout << timestamp << ',' << foreground << '\n';
        }
        return times->samples.empty() ? 4 : 0;
    } catch (const hresult_error& error) {
        std::wcerr << error.message().c_str() << L'\n';
        return 1;
    } catch (const std::exception& error) {
        std::cerr << error.what() << '\n';
        return 2;
    }
}
