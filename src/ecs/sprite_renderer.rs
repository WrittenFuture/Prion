use std::path::PathBuf;
use crate::ecs::base_entity::Describe;

pub struct SpriteRenderer {
    pub(crate) texture_path: PathBuf,

}
impl SpriteRenderer {
    pub fn new(texture_path: PathBuf) -> SpriteRenderer {
        SpriteRenderer {
            texture_path
        }
    }
}
impl Describe for SpriteRenderer {
    fn describe(&self) {
        println!("SpriteRenderer::describe()");
    }
}