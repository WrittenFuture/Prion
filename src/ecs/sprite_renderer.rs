use crate::ecs::base_entity::Describe;

pub struct SpriteRenderer {

}
impl SpriteRenderer {
    pub fn new() -> SpriteRenderer {
        SpriteRenderer {

        }
    }
}
impl Describe for SpriteRenderer {
    fn describe(&self) {
        println!("SpriteRenderer::describe()");
    }
}