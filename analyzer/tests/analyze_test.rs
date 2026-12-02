use std::fs;
use std::path::Path;
use std::process::Command;
use tempfile::TempDir;

#[test]
fn analyzes_synthetic_laravel_project_and_preserves_resumable_status() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();

    fs::create_dir_all(root.join("routes")).unwrap();
    fs::create_dir_all(root.join("app/Models")).unwrap();
    fs::create_dir_all(root.join("app/Http/Controllers")).unwrap();
    fs::create_dir_all(root.join("database/migrations")).unwrap();

    fs::write(
        root.join("composer.json"),
        r#"{
  "require": {
    "php": "^8.2",
    "laravel/framework": "^11.0",
    "laravel/sanctum": "^4.0",
    "laravel/cashier": "^15.0"
  }
}"#,
    )
    .unwrap();

    fs::write(
        root.join("routes/api.php"),
        r#"<?php
use Illuminate\Support\Facades\Route;
use App\Http\Controllers\PostController;

Route::get('/posts', [PostController::class, 'index']);
Route::post('/posts', [PostController::class, 'store']);
"#,
    )
    .unwrap();

    fs::write(
        root.join("app/Models/Post.php"),
        r#"<?php
namespace App\Models;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Factories\HasFactory;

class Post extends Model {
    use HasFactory;
    public function user() {}
}
"#,
    )
    .unwrap();

    fs::write(
        root.join("app/Http/Controllers/PostController.php"),
        r#"<?php
namespace App\Http\Controllers;
use App\Models\Post;

class PostController extends Controller {
    public function index() {}
    public function store() {}
}
"#,
    )
    .unwrap();

    fs::write(
        root.join("database/migrations/2026_01_01_000000_create_posts_table.php"),
        "<?php\n",
    )
    .unwrap();

    let out_dir = root.join(".migration");
    let bin = env!("CARGO_BIN_EXE_laravel-rust-migrate");

    let status = Command::new(bin)
        .args([
            "analyze",
            root.to_str().unwrap(),
            "--output-dir",
            out_dir.to_str().unwrap(),
        ])
        .status()
        .unwrap();
    assert!(status.success());

    let manifest_path = out_dir.join("migration-manifest.json");
    assert!(manifest_path.is_file());
    assert!(out_dir.join("dependency-graph.json").is_file());
    assert!(out_dir.join("package-compatibility.json").is_file());
    assert!(out_dir.join("migration-report.md").is_file());

    let manifest_raw = fs::read_to_string(&manifest_path).unwrap();
    let mut manifest: serde_json::Value = serde_json::from_str(&manifest_raw).unwrap();
    assert_eq!(manifest["detected_laravel_version"], "11.x");
    assert_eq!(manifest["total_routes"], 2);
    assert_eq!(manifest["total_models"], 1);
    assert_eq!(manifest["total_controllers"], 1);
    assert_eq!(manifest["total_migrations"], 1);

    // Mark first route as verified and re-run to confirm resumability
    manifest["routes"][0]["status"] = serde_json::json!("verified");
    fs::write(
        &manifest_path,
        serde_json::to_string_pretty(&manifest).unwrap(),
    )
    .unwrap();

    let rerun = Command::new(bin)
        .args([
            "analyze",
            root.to_str().unwrap(),
            "--output-dir",
            out_dir.to_str().unwrap(),
        ])
        .status()
        .unwrap();
    assert!(rerun.success());

    let updated: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&manifest_path).unwrap()).unwrap();
    assert_eq!(updated["routes"][0]["status"], "verified");
    assert_eq!(updated["routes"][1]["status"], "pending");
}

#[test]
fn analyzes_bundled_laravel_php_reference() {
    let ref_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../laravel-php");
    if !ref_dir.is_dir() {
        return;
    }

    let tmp = TempDir::new().unwrap();
    let bin = env!("CARGO_BIN_EXE_laravel-rust-migrate");

    let output = Command::new(bin)
        .args([
            "analyze",
            ref_dir.to_str().unwrap(),
            "--output-dir",
            tmp.path().to_str().unwrap(),
        ])
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(tmp.path().join("migration-manifest.json").is_file());
}
