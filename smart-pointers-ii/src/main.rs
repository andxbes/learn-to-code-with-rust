#[derive(Debug)]
struct Photo {
    title: String,
    likes: usize,
    tags: Vec<String>,
}

impl Photo {
    fn new(title: &str) -> Self {
        Self {
            title: title.to_string(),
            likes: 0,
            tags: vec![],
        }
    }

    fn like(&mut self) {
        self.likes += 1;
    }

    fn add_tag(&mut self, tag: &str) {
        self.tags.push(tag.to_string());
    }
}

struct Album {
    name: String,
    photos: Vec<Photo>,
}

impl Album {
    fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            photos: vec![],
        }
    }

    fn add_photo(&mut self, photo: Photo) {
        self.photos.push(photo);
    }

    fn total_likes(&mut self) -> usize {
        self.photos.iter().map(|photo| photo.likes).sum()
    }
}

fn main() {
    let sunset_photo = Photo::new("Sunset");
    let mountain_photo = Photo::new("Mountain");

    let mut vocation_album = Album::new("Vacation");

    vocation_album.add_photo(sunset_photo);
    vocation_album.add_photo(mountain_photo);

    let mut favorites_album = Album::new("Favorites");

    favorites_album.add_photo(sunset_photo);
    favorites_album.add_photo(mountain_photo);
}
