use crate::ecs::base_entity::Describe;

pub struct SpriteRenderer {

}
impl SpriteRenderer {

}
impl Describe for SpriteRenderer {
    fn describe(&self) {
        println!("SpriteRenderer::describe()");
    }
}