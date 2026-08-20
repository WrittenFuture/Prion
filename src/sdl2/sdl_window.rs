use crate::ecs::sprite_renderer::SpriteRenderer;
use crate::ecs::base_entity::*;
use sdl2::{render::Canvas, video::Window, pixels::Color, EventPump, event::{Event, WindowEvent},};
use sdl2::image::LoadTexture;
use sdl2::rect::Rect;
use sdl2::render::TextureCreator;
use sdl2::video::WindowContext;
use sdl2::VideoSubsystem;
use wgpu::Texture;

pub struct Renderer {
    canvas: Canvas<Window>,
    event_pump: EventPump,
    texture_creator: TextureCreator<WindowContext>,
    width: i32,
    height: i32,
    pos_x: i32,
    pos_y: i32,
}

impl Renderer {

    pub fn new(
        video: &sdl2::VideoSubsystem,
        width: u32,
        height: u32,
        event_pump: EventPump,
    ) -> Result<Self, String> {
        let window = video
            .window("Prion", width, height)
            .position_centered()
            .build()
            .map_err(|e| e.to_string())?;

        let canvas = window
            .into_canvas()
            .accelerated()
            .present_vsync()
            .build()
            .map_err(|e| e.to_string())?;

        let w = width as i32;
        let h = height as i32;

        let texture_creator = canvas.texture_creator();

        Ok(Self { canvas, event_pump, texture_creator, width: w, height: h, pos_x: 0, pos_y: 0})
    }

    pub fn begin_frame(&mut self) -> bool{
        self.canvas.set_draw_color(Color::RGB(20, 20, 30));
        self.canvas.clear();

        // handle events

        for event in self.event_pump.poll_iter() {
            match event {
                Event::Quit { .. } => {return Renderer::exit();},

                Event::Window {
                    win_event: WindowEvent::Resized(w, h),
                    ..
                } => {
                    self.width = w;
                    self.height = h;

                    println!("resized: {}x{}", self.width, self.height);
                }

                Event::Window {
                    win_event: WindowEvent::SizeChanged(w, h),
                    ..
                } => {
                    self.width = w;
                    self.height = h;

                    println!("size changed: {}x{}", self.width, self.height);
                }

                Event::Window {
                    win_event: WindowEvent::Moved(new_x, new_y),
                    ..
                } => {
                    self.pos_x = new_x;
                    self.pos_y = new_y;

                    println!("moved: {new_x}, {new_y}");
                }

                _ => {}
            }
        }
        return true;
    }

    pub fn end_frame(&mut self) {
        self.canvas.present();
    }

    // static function probably unnesacary here
    fn exit() -> bool
    {
        println!("quiting...");
        false
    }

    // TODO: stop loading textures every frame
    pub fn render(&mut self, components: Vec<(&SpriteRenderer, &Transform)>)
    {
        let mut textures= Vec::new();

        for component in components.iter()
        {
            let ( component_path, _) = component.clone();
            let path = component_path.texture_path.clone();
            let texture = self.texture_creator
                .load_texture(path)
                .unwrap();

            let (_, transform) = *component;

            textures.push((texture, transform));

        }

        let mut iter = 0;
        for texture in textures
        {

            let (renderable_texture, _) = texture;
            let (_, transform) = texture;
            let (x,y) = transform.get_pos();
            let  (mut scale_x, mut scale_y) = transform.get_scale();
            scale_y = scale_y * 128.0;
            scale_x = scale_x * 128.0;
            self.canvas
                .copy(
                    &renderable_texture,
                    None,
                    Rect::new(x as i32, y as i32, scale_x as u32, scale_y as u32),
                )
                .unwrap();
        }

    }

}