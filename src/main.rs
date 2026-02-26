use std::collections::HashSet;
use std::fs;
use std::path::Path;

fn main() -> std::io::Result<()> {
    //1. กำหนด Folder ที่ต้องจัดการ (ระวัง!! ใส่ Path ให้ถูกต้อง)
    let target_path = Path::new("D:\\Test_delete_file");

    //2. สร้างรายการไฟล์ที่ ห้ามลบ
    let mut whitelist = HashSet::new();
    whitelist.insert("keepme.txt");

    if target_path.exists() && target_path.is_dir() {
        cleanup_directory(target_path, &whitelist)?;
        println!("Cleanup completed successfully!");
    } else {
        println!("Target path does not exist or is not a directory.");
    }

    Ok(())
}

fn cleanup_directory(path: &Path, whitelist: &HashSet<&str>) -> std::io::Result<()> {
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let entry_path = entry.path();

        if entry_path.is_dir() {
            // ถ้าเป็นโฟลเดอร์ย่อย ให้เข้าไปจัดการข้างในต่อ
            cleanup_directory(&entry_path, whitelist)?;
        } else {
            // ดึงชื่อไฟล์ออกมาตรวจสอบ
            let file_name = entry_path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("");

            // ถ้าชื่อไฟล์ไม่อยู่ใน whitelist ให้ลบ
            if !whitelist.contains(file_name) {
                println!("Deleting file: {:?}", entry_path);
                fs::remove_file(entry_path)?;
            }
        }
    }

    Ok(())
}
