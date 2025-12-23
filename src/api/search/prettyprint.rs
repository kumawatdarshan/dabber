use crate::api::search::schema::{Album, AudioQuality, MusicSearchResponse, Track, TrackId};
use comfy_table::modifiers::UTF8_ROUND_CORNERS;
use comfy_table::presets::UTF8_FULL;
use comfy_table::{Cell, Color, Table};
use std::fmt::Display;

impl Display for AudioQuality {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let x = if self.is_hi_res {
            format!(
                "Hi-Res ({}bit/{}kHz)",
                self.maximum_bit_depth, self.maximum_sampling_rate
            )
        } else {
            format!("{}bit", self.maximum_bit_depth)
        };

        f.write_str(&x)
    }
}

impl Display for TrackId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TrackId::String(s) => write!(f, "{}", s),
            TrackId::Integer(i) => write!(f, "{}", i),
        }
    }
}

/// (HeaderName, Color)
pub struct Column(&'static str, Color);

pub trait TableDrawable {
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
            Cell::new(self.audio_quality),
        ]
    }
}

impl TableDrawable for Album {
    const COLUMNS: &'static [Column] = &[
        Column("ID", Color::Cyan),
        Column("Title", Color::Green),
        Column("Artist", Color::Magenta),
        Column("Genre", Color::Yellow),
        Column("Quality", Color::Blue),
    ];

    fn as_row(&self) -> Vec<Cell> {
        vec![
            Cell::new(&self.id),
            Cell::new(&self.title),
            Cell::new(&self.artist),
            Cell::new(&self.genre),
            Cell::new(self.audio_quality),
        ]
    }
}

impl<T: TableDrawable> MusicSearchResponse<T> {
    pub fn display_table(&self) {
        if self.items.is_empty() {
            println!("No results found.");
            return;
        }

        let mut table = Table::new();

        table
            .load_preset(UTF8_FULL)
            .apply_modifier(UTF8_ROUND_CORNERS)
            .set_header(T::headers());

        for item in &self.items {
            table.add_row(item.as_row());
        }

        println!("{table}");

        let currently_shown = self
            .pagination
            .returned
            .or(self.pagination.loaded)
            .unwrap_or(0);

        println!(
            " Showing {} of {} results",
            currently_shown, self.pagination.total
        );
    }
}
