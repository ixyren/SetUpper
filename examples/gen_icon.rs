use std::fs::{self, File};
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let svg_path = Path::new("assets/logo.svg");
    let svg_data = fs::read(svg_path)?;

    let options = resvg::usvg::Options::default();
    let tree = resvg::usvg::Tree::from_data(&svg_data, &options)?;
    let orig_size = tree.size();

    let sizes: &[u32] = &[16, 24, 32, 48, 64, 128, 256];
    let mut icon_dir = ico::IconDir::new(ico::ResourceType::Icon);

    for &sz in sizes {
        let mut pixmap = resvg::tiny_skia::Pixmap::new(sz, sz)
            .ok_or_else(|| format!("No se pudo crear pixmap de {sz}x{sz}"))?;
        let sx = sz as f32 / orig_size.width();
        let sy = sz as f32 / orig_size.height();
        let transform = resvg::tiny_skia::Transform::from_scale(sx, sy);
        resvg::render(&tree, transform, &mut pixmap.as_mut());

        if sz == 256 {
            pixmap.save_png("assets/logo-256.png")?;
        }

        let image = ico::IconImage::from_rgba_data(sz, sz, pixmap.take());
        icon_dir.add_entry(ico::IconDirEntry::encode(&image)?);
    }

    let ico_file = File::create("assets/logo.ico")?;
    icon_dir.write(ico_file)?;
    println!("Generados assets/logo.ico y assets/logo-256.png");
    Ok(())
}
