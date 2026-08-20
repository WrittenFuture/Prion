use std::any::Any;

pub type Entity = usize;

// component contains a vector of components
// the component of any givin entity is at the index of the entity ID
pub struct Component<T> {
    pub components: Vec<Option<T>>,
}

impl<T: Describe + 'static> Component<T>
{
    pub fn describe(&self, entity_id: usize)
    {
        if self.components.len() > entity_id
        {
            if self.components[entity_id].is_some()
            {
                if let Some(component_to_describe) = &self.components[entity_id] {
                    component_to_describe.describe();
                }
            }
        }
        else
        {
            println!("Error, cannot describe entity that does not yet exist");
        }
    }
}

pub struct Transform
{
    pos_x: f32,
    pos_y: f32,

    scale_x: f32,
    scale_y: f32,

    rotation: f32,
}

impl Transform
{
    pub fn new() -> Self
    {
        Transform {
            pos_x: 0.0,
            pos_y: 0.0,
            scale_x: 0.0,
            scale_y: 0.0,
            rotation: 0.0,
        }
    }

    pub fn set_pos(&mut self, x: f32, y: f32)
    {
        self.pos_x = x;
        self.pos_y = y;
    }

    pub fn get_pos(&self) -> (f32, f32)
    {
        (self.pos_x.clone(), self.pos_y.clone())
    }

    pub fn get_scale(&self) -> (f32, f32){(self.scale_x, self.scale_y)}
    pub fn set_scale(&mut self, x: f32, y: f32)
    {
        self.scale_x = x;
        self.scale_y = y;
    }

    pub fn set_rotation(&mut self, rotation: f32)
    {
        self.rotation = rotation;
    }
}

impl Describe for Transform
{
    fn describe(&self)
    {
        println!("Position X: {} Y: {}", self.pos_x, self.pos_y);
        println!("Scale X: {} Y: {}", self.scale_x, self.scale_y);
        println!("Rotation: {}", self.rotation);
    }
}

pub struct Name
{
    name:String,
}

impl Name
{
    pub fn new(name:String) -> Self
    {
        Name { name }
    }
}

// TODO: this should also take care of things that every component should have
impl Describe for Name
{
    fn describe(&self)
    {
        println!("Name: {}", self.name);
    }
}

pub trait Describe
{
    fn describe(&self);
}

pub trait VecDescribe
{
    fn describe_all(&self);

    fn describe(&self, entity_id: usize);


    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

impl<T: Describe + 'static> VecDescribe for Component<T> {
    fn describe(&self, entity_id: usize) {
        if let Some(Some(component)) = self.components.get(entity_id) {
            component.describe();
        }
    }

    fn describe_all(&self) {
        println!("Please implement describe all in base_entity.rs")
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}