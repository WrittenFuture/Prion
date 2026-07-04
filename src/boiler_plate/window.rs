
extern crate glfw;
extern crate gl;
extern crate gl_loader;

use glfw::{Action, Context, GlfwReceiver, Key, PWindow};
use glfw::fail_on_errors;
use crate::boiler_plate::input_handler::InputHandler;

pub struct Window
{
        glfw: glfw::Glfw,
        glfw_window: PWindow,
        glfw_events: GlfwReceiver<(f64, glfw::WindowEvent)>,
}

impl Window
{
        pub fn new(width:u32, height:u32, mut name:Option<&str>) -> Self
        {
                println!("new window with width: {} height: {}", width, height);
                let mut glfw = glfw::init(fail_on_errors!()).unwrap();

                // if name is empty fill it in with defualt
                if name.is_none() {
                        name = Some("Defualt GLFW name");
                }
                else
                {
                        println!("GLFW name found: {}", name.unwrap());
                }

                let (mut glfw_window, glfw_events) = glfw.create_window(
                                                              width,
                                                              height,
                                                              name.unwrap(),
                                                              glfw::WindowMode::Windowed
                ).expect("Failed to create GLFW window.");

                glfw_window.make_current();
                glfw_window.set_key_polling(true);

                // Load OpenGL library.
                gl_loader::init_gl();
                // Load all the OpenGL function pointer using the `gl` crate.
                gl::load_with(|symbol| gl_loader::get_proc_address(symbol) as *const _);
                // Unload the OpenGL library.
                gl_loader::end_gl();


                Window
                {
                        glfw,
                        glfw_window,
                        glfw_events,
                }
        }


        pub fn window_frame(&mut self, input_handler:&mut InputHandler)
        {
                // gl functions are inherently unsafe
                unsafe {
                        gl::ClearColor(0.2f32, 0.5f32, 0.5f32, 1.0f32);
                        gl::Clear(gl::COLOR_BUFFER_BIT);
                }


                self.glfw_window.swap_buffers();

                self.glfw.poll_events();

                // push all inputs to input_handler
                for (_, event) in glfw::flush_messages(&self.glfw_events) {
                        match event {
                                glfw::WindowEvent::Key( key, _, Action::Press, _) => {
                                        input_handler.update(key, Action::Press)
                                },
                                glfw::WindowEvent::Key( key, _, Action::Repeat, _) => {
                                        input_handler.update(key, Action::Repeat)
                                },
                                glfw::WindowEvent::Key( key, _, Action::Release, _) => {
                                        input_handler.update(key, Action::Release)
                                },
                                _ => {},
                        }
                }
        }
}