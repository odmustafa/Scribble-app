use rusqlite::{params, Connection, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Guide {
    pub id: String,
    pub title: String,
    pub created_at: String,
    pub metadata: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Step {
    pub id: String,
    pub guide_id: String,
    pub step_number: usize,
    pub action_type: String,
    pub description: String,
    pub screenshot_path: Option<String>,
    pub annotated_path: Option<String>,
    pub thumbnail: Option<Vec<u8>>,
    pub click_x: Option<i32>,
    pub click_y: Option<i32>,
    pub element_text: Option<String>,
    pub element_role: Option<String>,
    pub window_title: Option<String>,
    pub app_name: Option<String>,
    pub timestamp: String,
    pub metadata: Option<String>,
}

pub struct Database {
    conn: Connection,
}

impl Database {
    pub fn new() -> Result<Self> {
        let db_path = Self::get_db_path();
        
        // Create parent directory if it doesn't exist
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent).ok();
        }
        
        let conn = Connection::open(db_path)?;
        
        // Initialize schema
        conn.execute(
            "CREATE TABLE IF NOT EXISTS guides (
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                created_at TEXT NOT NULL,
                metadata TEXT
            )",
            [],
        )?;
        
        conn.execute(
            "CREATE TABLE IF NOT EXISTS steps (
                id TEXT PRIMARY KEY,
                guide_id TEXT NOT NULL,
                step_number INTEGER NOT NULL,
                action_type TEXT NOT NULL,
                description TEXT NOT NULL,
                screenshot_path TEXT,
                annotated_path TEXT,
                thumbnail BLOB,
                click_x INTEGER,
                click_y INTEGER,
                element_text TEXT,
                element_role TEXT,
                window_title TEXT,
                app_name TEXT,
                timestamp TEXT NOT NULL,
                metadata TEXT,
                FOREIGN KEY (guide_id) REFERENCES guides(id) ON DELETE CASCADE
            )",
            [],
        )?;
        
        conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_steps_guide_id ON steps(guide_id)",
            [],
        )?;
        
        Ok(Self { conn })
    }
    
    fn get_db_path() -> PathBuf {
        let mut path = dirs::data_local_dir().unwrap_or_else(|| PathBuf::from("."));
        path.push("steprecorder");
        path.push("database.db");
        path
    }
    
    pub fn create_guide(&mut self, title: &str) -> Result<Guide> {
        let guide = Guide {
            id: uuid::Uuid::new_v4().to_string(),
            title: title.to_string(),
            created_at: chrono::Utc::now().to_rfc3339(),
            metadata: None,
        };
        
        self.conn.execute(
            "INSERT INTO guides (id, title, created_at, metadata) VALUES (?1, ?2, ?3, ?4)",
            params![&guide.id, &guide.title, &guide.created_at, &guide.metadata],
        )?;
        
        // Create screenshots directory for this guide
        let screenshots_dir = Self::get_screenshots_dir(&guide.id);
        std::fs::create_dir_all(screenshots_dir).ok();
        
        Ok(guide)
    }
    
    pub fn get_guide(&self, id: &str) -> Result<Guide> {
        let mut stmt = self.conn.prepare(
            "SELECT id, title, created_at, metadata FROM guides WHERE id = ?1"
        )?;
        
        stmt.query_row(params![id], |row| {
            Ok(Guide {
                id: row.get(0)?,
                title: row.get(1)?,
                created_at: row.get(2)?,
                metadata: row.get(3)?,
            })
        })
    }
    
    pub fn get_all_guides(&self) -> Result<Vec<Guide>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, title, created_at, metadata FROM guides ORDER BY created_at DESC"
        )?;
        
        let guides = stmt.query_map([], |row| {
            Ok(Guide {
                id: row.get(0)?,
                title: row.get(1)?,
                created_at: row.get(2)?,
                metadata: row.get(3)?,
            })
        })?;
        
        guides.collect()
    }
    
    pub fn delete_guide(&mut self, id: &str) -> Result<()> {
        // Delete screenshots directory
        let screenshots_dir = Self::get_screenshots_dir(id);
        std::fs::remove_dir_all(screenshots_dir).ok();
        
        // Delete from database (cascade will delete steps)
        self.conn.execute("DELETE FROM guides WHERE id = ?1", params![id])?;
        
        Ok(())
    }
    
    pub fn add_step(&mut self, step: &Step) -> Result<()> {
        self.conn.execute(
            "INSERT INTO steps (
                id, guide_id, step_number, action_type, description,
                screenshot_path, annotated_path, thumbnail,
                click_x, click_y, element_text, element_role,
                window_title, app_name, timestamp, metadata
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
            params![
                &step.id, &step.guide_id, step.step_number as i64, &step.action_type,
                &step.description, &step.screenshot_path, &step.annotated_path,
                &step.thumbnail, &step.click_x, &step.click_y, &step.element_text,
                &step.element_role, &step.window_title, &step.app_name,
                &step.timestamp, &step.metadata
            ],
        )?;
        
        Ok(())
    }
    
    pub fn get_guide_steps(&self, guide_id: &str) -> Result<Vec<Step>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, guide_id, step_number, action_type, description,
                    screenshot_path, annotated_path, thumbnail,
                    click_x, click_y, element_text, element_role,
                    window_title, app_name, timestamp, metadata
             FROM steps WHERE guide_id = ?1 ORDER BY step_number ASC"
        )?;
        
        let steps = stmt.query_map(params![guide_id], |row| {
            Ok(Step {
                id: row.get(0)?,
                guide_id: row.get(1)?,
                step_number: row.get::<_, i64>(2)? as usize,
                action_type: row.get(3)?,
                description: row.get(4)?,
                screenshot_path: row.get(5)?,
                annotated_path: row.get(6)?,
                thumbnail: row.get(7)?,
                click_x: row.get(8)?,
                click_y: row.get(9)?,
                element_text: row.get(10)?,
                element_role: row.get(11)?,
                window_title: row.get(12)?,
                app_name: row.get(13)?,
                timestamp: row.get(14)?,
                metadata: row.get(15)?,
            })
        })?;
        
        steps.collect()
    }
    
    fn get_screenshots_dir(guide_id: &str) -> PathBuf {
        let mut path = dirs::data_local_dir().unwrap_or_else(|| PathBuf::from("."));
        path.push("steprecorder");
        path.push("screenshots");
        path.push(guide_id);
        path
    }
}

impl Clone for Database {
    fn clone(&self) -> Self {
        Self::new().expect("Failed to clone database")
    }
}
