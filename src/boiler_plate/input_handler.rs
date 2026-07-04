use std::collections::HashSet;
use glfw::{Key, Action};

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
    pressed_keys: HashSet<Key>,
    held_keys: HashSet<Key>,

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

    pub fn update(&mut self, key:Key, action:Action)
    {
        // update individually for each type of action
        if action == Action::Press {
            self.pressed_keys.insert(key);
            println!("Key {:?} pressed", key);
        }

        if action == Action::Repeat {
            self.held_keys.remove(&key);
            println!("Key {:?} held", key);
        }

        if action == Action::Release {
            self.pressed_keys.remove(&key);
            self.held_keys.remove(&key);
            println!("Key {:?} released", key);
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
        if self.pressed_keys.contains(&Key::Escape)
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