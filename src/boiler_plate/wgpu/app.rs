use crate::boiler_plate::input_handler::InputHandler;
use crate::boiler_plate::wgpu::state::State;
use crate::ecs::ecs::*;
use std::sync::Arc;
use winit::application::ApplicationHandler;
use winit::event::{KeyEvent, WindowEvent};
use winit::event_loop::ActiveEventLoop;
use winit::keyboard::PhysicalKey;
use winit::window::Window;

pub struct App {
    state: Option<State>,
    input_handler: InputHandler,

    ecs: ECS
}

impl App {
    pub fn new(ecs: ECS) -> Self {
        Self {
            state: None,
            input_handler: InputHandler::new(),

            ecs,
        }
    }

    pub fn get_input_handler_mut(&mut self) -> &mut InputHandler
    {
        &mut self.input_handler
    }
    pub fn get_ecs_mut(&mut self) -> &mut ECS {&mut self.ecs}

}

impl ApplicationHandler<State> for App {

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {

        self.input_handler.propagate();

        let mouse= self.input_handler.get_mouse_mut();

        let should_quit: &bool = self.input_handler.should_quit();
        if *should_quit {
            return;
        }
    }
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        #[allow(unused_mut)]
        let mut window_attributes = Window::default_attributes();

        let window = Arc::new(event_loop.create_window(window_attributes).unwrap());

        self.state = Some(pollster::block_on(State::new(window)).unwrap());


    }

    #[allow(unused_mut)]
    fn user_event(&mut self, _event_loop: &ActiveEventLoop, mut event: State) {
        self.state = Some(event);
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: winit::window::WindowId,
        event: WindowEvent,
    ) {
        let state = match &mut self.state {
            Some(canvas) => canvas,
            None => return,
        };

        if *self.input_handler.should_quit()
        {
            event_loop.exit();
        }

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => state.resize(size.width, size.height),
            WindowEvent::RedrawRequested => {
                state.update();
                match state.render() {
                    Ok(_) => {}
                    Err(e) => {
                        // Log the error and exit gracefully
                        log::error!("{e}");
                        event_loop.exit();
                    }
                }
            }
            WindowEvent::MouseInput { state, button, .. } =>{
                self.input_handler.get_mouse_mut().update_buttons(button, state);
            },
            WindowEvent::CursorMoved { position, .. } => {
                self.input_handler.get_mouse_mut().update_pos(position);
            },
            WindowEvent::KeyboardInput {
                event:
                KeyEvent {
                    physical_key: PhysicalKey::Code(code),
                    state: key_state,
                    repeat: key_repeat,
                    ..
                },
                ..
            } => {
                self.input_handler.update(code, key_state, key_repeat);
            },
            _ => {}
        }
    }
}