use std::collections::HashMap;
use std::any::Any;
use std::any::TypeId;
use std::path::Components;
use crate::ecs::base_entity::*;


pub struct TestLevel
{
    components: HashMap<TypeId, Box<dyn Any>>,
    entity: Entity,
}

impl TestLevel
{
    pub fn new() -> TestLevel
    {
        println!("create TestLevel");
        TestLevel {
            components: HashMap::new(),
            entity: 0,
        }
    }

    // register all the component types used
    pub fn init_level(&mut self)
    {
        self.register_component::<Transform>();
        self.register_component::<Name>();
    }

    pub fn register_component<T: 'static>(&mut self)
    {
        // if the component is already registered return
        if self.components.contains_key(&TypeId::of::<Component<T>>()) {
            return;
        }

        // you want a component with a vector of type T not T directly
        let components = Component::<T>
        {
            components: Vec::new(),
        };

        // push to hash map
        self.components.insert(
            TypeId::of::<T>(),
            Box::new(components)
        );
    }

    //TODO: implement error handling for these generic function
    pub fn new_entity_component<T: 'static>(&mut self, entity_id: usize, new_component: T)
    {
        println!("attempting to create entity component");

        // make sure component is already registered
        self.register_component::<T>();

        // grab components of type T from the hash map
        let suspect_components = self.get_component::<T>();

        if suspect_components.is_some()
        {
            let needed_components = suspect_components.unwrap();

            if needed_components.components.len() > entity_id
            {
                // if component exists warn about replacement
                if (needed_components.components[entity_id].is_some())
                {
                    println!("entity component already exists, replacing component");
                }

                // set the component of entity_id to the passed in component
                needed_components.components[entity_id] = Some(new_component);
            }
            else
            {
                // if the vector is not yet this long, push entity onto vector
                needed_components.components.push(Some(new_component));
            }

            println!("Entity component created successfully");
        }
        else
        {
            println!("Entity component does not exist");
        }
    }

    fn get_component<T: 'static>(&mut self) -> Option<&mut Component<T>>
    {
        self.components.get_mut(&TypeId::of::<T>())?.downcast_mut::<Component<T>>()

    }

    // same as above but public and returns immut ref
    pub fn get_component_ref<T: 'static>(&self) -> Option<&Component<T>>
    {
        self.components.get(&TypeId::of::<T>())?.downcast_ref::<Component<T>>()
    }

    // promise comppiler that type T implements Describe
    pub fn describe<T: Describe + 'static>(&self, entity_id: usize)
    {
        if let Some(component_ref) = self.get_component_ref::<T>()
        {
            component_ref.describe(entity_id);
        }

    }

    pub fn run_level()
    {

    }
}

