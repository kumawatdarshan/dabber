use comfy_table::{Cell, Color, Table, modifiers::UTF8_ROUND_CORNERS, presets::UTF8_FULL};

use crate::{
    api::{
        domain::{Album, Artist, HasReleaseDate, Track},
        search::types::SearchOutput,
    },
    cli::OutputFormat,
};

/// Column definition for table headers
struct Column(&'static str, Color);

/// Types that can be displayed as table rows
trait TableDrawable {
    const COLUMNS: &'static [Column];

    fn headers() -> Vec<Cell> {
        Self::COLUMNS
            .iter()
            .map(|col| Cell::new(col.0).fg(col.1))
            .collect()
    }

    fn as_row(&self) -> Vec<Cell>;
}

impl TableDrawable for Track {
    const COLUMNS: &'static [Column] = &[
        Column("ID", Color::Cyan),
        Column("Title", Color::Green),
        Column("Artist", Color::Magenta),
        Column("Album", Color::Yellow),
        Column("Quality", Color::Blue),
    ];

    fn as_row(&self) -> Vec<Cell> {
        vec![
            Cell::new(self.id.to_string()),
            Cell::new(&self.title),
            Cell::new(&self.artist),
            Cell::new(&self.album_title),
            Cell::new(self.audio_quality.to_string()),
        ]
    }
}

impl TableDrawable for Album {
    const COLUMNS: &'static [Column] = &[
        Column("ID", Color::Cyan),
        Column("Title", Color::Green),
        Column("Artist", Color::Magenta),
        Column("Year", Color::Yellow),
        Column("Tracks", Color::Blue),
        Column("Quality", Color::Blue),
    ];

    fn as_row(&self) -> Vec<Cell> {
        let year = self.release_date.split('-').next().unwrap_or("N/A");
        vec![
            Cell::new(self.id.clone().unwrap_or_default()),
            Cell::new(&self.title),
            Cell::new(&self.artist),
            Cell::new(year),
            Cell::new(self.track_count.to_string()),
            Cell::new(self.audio_quality.to_string()),
        ]
    }
}

/// Helper to render a table from any TableDrawable items
fn render_table<T: TableDrawable + Clone + HasReleaseDate>(items: &[T]) {
    let mut items = items.to_vec();

    items.sort_by(|a, b| a.release_date().cmp(b.release_date()));

    if items.is_empty() {
        println!("No results found.");
        return;
    }

    let mut table = Table::new();
    table
        .load_preset(UTF8_FULL)
        .apply_modifier(UTF8_ROUND_CORNERS)
        .set_header(T::headers());

    for item in items {
        table.add_row(item.as_row());
    }

    println!("{}", table);
}

fn draw_artist(artist: &Artist) {
    println!("\n━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("Artist: {}", artist.name);
    let count = artist.albums_count.unwrap_or_default();
    println!("Total Albums: {}", count);
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
}

impl SearchOutput {
    pub fn display(&self, format: OutputFormat) {
        match format {
            OutputFormat::Table => self.display_table(),
        }
    }

    fn display_table(&self) {
        match self {
            Self::Tracks(tracks) => render_table(tracks),
            Self::Albums(albums) => render_table(albums),
            Self::Artist(disco) => {
                draw_artist(&disco.artist);

                let mut albums: Vec<Album> = disco.albums.clone();

                albums.sort_by_key(|x| x.release_date.clone());

                if !albums.is_empty() {
                    render_table(&albums);
                } else {
                    println!("No albums in discography.");
                }
            }
            Self::All {
                tracks,
                albums,
                discography,
            } => {
                render_table(tracks);
                render_table(albums);
                render_table(&discography.albums);
            }
        }
    }
}
