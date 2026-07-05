use std::collections::HashSet;
use winit::event::ElementState;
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

    outputs: OutputHandler,
}

impl InputHandler
{
    pub fn new() -> Self
    {
        InputHandler {
            pressed_keys: HashSet::new(),
            held_keys: HashSet::new(),
            outputs: OutputHandler::new(),
        }
    }

    pub fn update(&mut self, key:KeyCode, element_state: ElementState, repeat:bool)
    {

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

    pub fn should_quit(&self) -> &bool
    {
        &self.outputs.should_quit()
    }
}