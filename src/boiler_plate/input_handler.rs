use std::collections::HashSet;
use winit::dpi::PhysicalPosition;
use winit::event::{ElementState, MouseButton};
use winit::keyboard::KeyCode;

struct OutputHandler
{
    should_quit: bool,
}

impl OutputHandler
{
    pub fn new() -> OutputHandler
    {
        OutputHandler { should_quit: false }
    }

    pub fn should_quit(&self) -> &bool
    {
        &self.should_quit
    }
}
pub struct InputHandler
{
    pressed_keys: HashSet<KeyCode>,
    held_keys: HashSet<KeyCode>,
    mouse: Mouse,

    outputs: OutputHandler,

}

impl InputHandler
{
    pub fn new() -> Self
    {
        InputHandler {
            pressed_keys: HashSet::new(),
            held_keys: HashSet::new(),
            mouse: Mouse::new(),
            outputs: OutputHandler::new(),
        }
    }

    pub fn update(&mut self, key:KeyCode, element_state: ElementState, repeat:bool)
    {

        println!("key: {:?}  element_state: {:?}  repeat: {:?}", key, element_state, repeat);

        match element_state
        {
            winit::event::ElementState::Pressed => {self.pressed_keys.insert(key); }
            winit::event::ElementState::Released => { self.pressed_keys.remove(&key); }
        }

        if repeat
        {
            self.held_keys.insert(key);
        }

    }


    pub fn propagate(&mut self)
    {
        // if no keys are pressed nothing happens
        if self.pressed_keys.is_empty()
        {
            return;
        }

        // this is where inputs are handled

        // if the escape key is pressed quit
        if self.pressed_keys.contains(&KeyCode::Escape)
        {
            println!("Quit key recived");
            self.outputs.should_quit = true;
        }

    }

    pub fn get_mouse_mut(&mut self) -> &mut Mouse
    {&mut self.mouse}


    pub fn should_quit(&self) -> &bool
    {
        &self.outputs.should_quit()
    }
}


pub struct Mouse
{
    mouse_pos: PhysicalPosition<f64>,
    buttons: HashSet<MouseButton>,
    buttons_held: HashSet<MouseButton>,
}

impl Mouse
{
    pub fn new() -> Self
    {
        Mouse
        {
            mouse_pos: PhysicalPosition::<f64>::default(),
            buttons: HashSet::new(),
            buttons_held: HashSet::new(),
        }
    }

    pub fn get_mouse_pos(&self) -> &PhysicalPosition<f64>
    {
        &self.mouse_pos
    }

    pub fn update_pos(&mut self, position: PhysicalPosition<f64>)
    {
        self.mouse_pos = position;
    }

    pub fn update_buttons(&mut self, button: MouseButton, state: ElementState)
    {
      match state
      {
          ElementState::Pressed => {
              // if it was also pressed last frame it is now held
              if self.buttons.contains(&button)
              {
                  self.buttons_held.insert(button);
              }
              self.buttons.insert(button);
          },
          ElementState::Released => {self.buttons.remove(&button);},
      }
    }
}