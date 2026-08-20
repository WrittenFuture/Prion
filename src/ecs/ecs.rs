use crate::ecs::base_entity::*;
use std::any::Any;
use std::any::TypeId;
use std::collections::HashMap;
use crate::ecs::sprite_renderer::SpriteRenderer;

pub struct ECS
{
    components: HashMap<TypeId, Box<dyn VecDescribe>>,
    types: Vec<TypeId>,
}

impl ECS
{
    pub fn new() -> ECS
    {
        println!("created ecs");
        ECS {
            components: HashMap::new(),
            types: Vec::new(),
        }
    }

    // register all the component types used
    pub fn init_ecs(&mut self)
    {
        
    }

    pub fn register_component<T: Describe + 'static>(&mut self)
    {
        // if the component is already registered return
        if self.components.contains_key(&TypeId::of::<T>()) {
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

        // add to known types

        self.types.push(TypeId::of::<T>());
    }

    //TODO: implement error handling for these generic function
    pub fn new_entity_component<T: Describe + 'static>(&mut self, entity_id: Entity, new_component: T)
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
                if needed_components.components[entity_id].is_some()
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

        if self.types.contains(&TypeId::of::<T>())
        {

        }
        else
        {
            self.types.push(TypeId::of::<T>());
        }
    }

    fn get_component<T: 'static>(&mut self) -> Option<&mut Component<T>>
    {
        self.components.get_mut(&TypeId::of::<T>())?.as_any_mut().downcast_mut::<Component<T>>()

    }

    // same as above but public and returns immut ref
    pub fn get_component_ref<T: 'static>(&self) -> Option<&Component<T>>
    {
        self.components.get(&TypeId::of::<T>())?.as_any().downcast_ref::<Component<T>>()
    }

    // promise compiler that type T implements Describe
    pub fn describe<T: Describe + 'static>(&self, entity_id: Entity)
    {
        if let Some(component_ref) = self.get_component_ref::<T>()
        {
            component_ref.describe(entity_id);
        }

    }

    pub fn describe_entity(&self, entity: Entity) {
        println!("attempting to detect entity: {}" , entity);
        for (_, component) in &self.components {
            component.describe(entity);
        }
    }

    pub fn get_all_similar_components<T: Describe + 'static>(
        &self,
    ) -> Vec<(Entity, &T)> {
        let mut result = Vec::new();

        if let Some(component) = self.get_component_ref::<T>() {
            for (entity_id, component) in component.components.iter().enumerate() {
                if let Some(component) = component {
                    result.push((entity_id, component));
                }
            }
        }

        result
    }

    pub fn get_ecs_mut(&mut self) -> &mut ECS {
        self
    }

}

