//! Reusable quick routines/macros for the Windows GUI.

use std::path::Path;

use serde::{Deserialize, Serialize};

pub const FILE: &str = "gui-routines.json";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Routine {
    pub name: String,
    pub prompt: String,
    pub mode: String,
    pub private_app: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoutineStore {
    pub routines: Vec<Routine>,
}

impl Default for RoutineStore {
    fn default() -> Self {
        RoutineStore {
            routines: starter_routines(),
        }
    }
}

pub fn starter_routines() -> Vec<Routine> {
    vec![
        Routine {
            name: "สรุปหน้าจอเป็นภาษาไทย".into(),
            prompt: "ช่วยอ่านเนื้อหาบนหน้าจอนี้และสรุปสั้นๆ เป็นภาษาไทย".into(),
            mode: "guide".into(),
            private_app: None,
        },
        Routine {
            name: "เปิด Notepad แล้วพิมพ์ข้อความ".into(),
            prompt: "พิมพ์ข้อความ สวัสดีครับ ลงใน Notepad".into(),
            mode: "background".into(),
            private_app: Some("notepad".into()),
        },
        Routine {
            name: "จัดระเบียบไฟล์ใน Downloads".into(),
            prompt: "ตรวจสอบไฟล์ในโฟลเดอร์ Downloads และเสนอแผนจัดหมวดหมู่ก่อนย้ายจริง".into(),
            mode: "dry-run".into(),
            private_app: None,
        },
    ]
}

impl RoutineStore {
    pub fn load(path: &Path) -> Self {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)
                .map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
        }
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| format!("serialize routines: {e}"))?;
        std::fs::write(path, json)
            .map_err(|e| format!("cannot write {}: {e}", path.display()))
    }

    pub fn add(&mut self, routine: Routine) {
        if routine.name.trim().is_empty() || routine.prompt.trim().is_empty() {
            return;
        }
        self.routines.push(routine);
    }

    pub fn remove(&mut self, name: &str) -> bool {
        let before = self.routines.len();
        self.routines.retain(|r| r.name != name);
        self.routines.len() != before
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starter_routines_and_crud() {
        let mut store = RoutineStore::default();
        assert_eq!(store.routines.len(), 3);
        store.add(Routine {
            name: "Test".into(),
            prompt: "hello".into(),
            mode: "dry-run".into(),
            private_app: None,
        });
        assert_eq!(store.routines.len(), 4);
        assert!(store.remove("Test"));
        assert!(!store.remove("NonExistent"));
        assert_eq!(store.routines.len(), 3);
    }
}
