use std::{cell::Cell, rc::Rc};

#[derive(Debug)]
struct Photo {
    title: String,
    likes: Cell<usize>,
    tags: Vec<String>,
}

impl Photo {
    fn new(title: &str) -> Self {
        Self {
            title: title.to_string(),
            likes: Cell::new(0),
            tags: vec![],
        }
    }

    fn like(&self) {
        self.likes.set(self.likes.get() + 1);
    }

    fn add_tag(&mut self, tag: &str) {
        self.tags.push(tag.to_string());
    }
}

struct Album {
    name: String,
    photos: Vec<Rc<Photo>>,
}

impl Album {
    fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            photos: vec![],
        }
    }

    fn add_photo(&mut self, photo: Rc<Photo>) {
        self.photos.push(photo);
    }

    fn total_likes(&mut self) -> usize {
        self.photos.iter().map(|photo| photo.likes.get()).sum()
    }
}

fn main() {
    let sunset_photo = Rc::new(Photo::new("Sunset"));
    let mountain_photo = Rc::new(Photo::new("Mountain"));

    let mut vocation_album = Album::new("Vacation");

    vocation_album.add_photo(Rc::clone(&sunset_photo));
    vocation_album.add_photo(Rc::clone(&mountain_photo));

    let mut favorites_album = Album::new("Favorites");

    favorites_album.add_photo(Rc::clone(&sunset_photo));
    // favorites_album.add_photo(Rc::clone(&mountain_photo));

    // println!("Sunset photo owners {}", Rc::strong_count(&sunset_photo));
    // println!(
    //     "Mountain photo owners {}",
    //     Rc::strong_count(&mountain_photo)
    // );

    sunset_photo.like();
    sunset_photo.like();
    mountain_photo.like();

    println!("Vacation album likes {}", vocation_album.total_likes());
    println!("Favorite album likes {}", favorites_album.total_likes());
}
