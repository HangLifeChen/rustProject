use winit::event_loop::EventLoop;
use tutorial1_window::wgpu1::WgpuAppHandler;
fn main() -> Result<(), impl std::error::Error> {
    env_logger::init();
    let events_loop = EventLoop::new().unwrap();
    let mut app = WgpuAppHandler::default();
    events_loop.run_app(&mut app)
}