# Golden Vertical Slice Example: `Posts` CRUD

This example illustrates how a single vertical slice (`Model → Validation & Auth → Handler → Route → Feature Test`) maps from **Laravel PHP** (`laravel-php/`) to **Laravel for Rust** (`laravel-rust/`).

> **Note:** Always cross-check macros and extractor signatures against your target repository's installed `laravel-rust` version and `.agents/skills/` docs.

---

## 1. Model (`app/Models/Post.php` → `src/models/post.rs`)

### Laravel PHP
```php
<?php

namespace App\Models;

use Illuminate\Database\Eloquent\Factories\HasFactory;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsTo;

class Post extends Model
{
    use HasFactory;

    protected $fillable = ['user_id', 'title', 'body'];

    public function user(): BelongsTo
    {
        return $this->belongsTo(User::class);
    }
}
```

### Laravel for Rust (`src/models/post.rs`)
```rust
use laravel::model::{Faker, IntoCreate, belongs_to, create, factory, model};
use laravel::time::Timestamp;

use super::User;

#[model]
pub struct Post {
    pub id: i64,
    pub user_id: i64,
    pub title: String,
    pub body: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Post {
    #[belongs_to]
    pub fn user(&self) -> BelongsTo<User> {
        belongs_to!(self, User, user_id)
    }
}

#[factory(Post)]
pub struct PostFactory;

impl PostFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Post> {
        create!(Post {
            title: fake.sentence(4),
            body: fake.paragraph(2),
        })
    }
}
```

---

## 2. Validation & Handler (`PostController.php` + `StorePostRequest.php` → `src/http/handlers/posts.rs`)

### Laravel PHP
```php
public function index()
{
    $posts = Post::with('user')->latest()->get();
    return Inertia::render('Posts/Index', ['posts' => $posts]);
}

public function store(StorePostRequest $request)
{
    $post = $request->user()->posts()->create($request->validated());
    return redirect()->route('posts.show', $post);
}
```

### Laravel for Rust (`src/http/handlers/posts.rs`)
```rust
use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Post, User};

#[laravel::input(fills = Post)]
pub struct StorePostInput {
    #[validate(length(min = 3, max = 255))]
    pub title: String,
    #[validate(length(min = 1))]
    pub body: String,
}

pub async fn index() -> laravel::Result<Page> {
    let posts = Post::query().with(Post::user).latest().get().await?;
    Ok(inertia::render("Posts/Index", props! { posts }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<StorePostInput>,
) -> laravel::Result<Redirect> {
    let post = Post::create(input.with_user_id(user.id)).await?;
    Ok(redirect!("/posts/{}", post.id))
}
```

---

## 3. Routes (`routes/web.php` → `src/routes/web.rs`)

```rust
use laravel::prelude::*;

use crate::http::handlers::posts;

pub fn routes(route: &mut Router) {
    route.get("/posts", posts::index);
    route.post("/posts", posts::store).middleware(auth());
}
```

---

## 4. Feature Test (`tests/Feature/PostTest.php` → `tests/posts.rs`)

```rust
use laravel::testing::prelude::*;

use app::models::{Post, User};

#[laravel::test]
async fn authenticated_users_can_create_posts(app: Application) {
    let user = User::factory().create().await;

    app.acting_as(&user)
        .post("/posts", json!({
            "title": "Hello Rust",
            "body": "Ported slice by slice."
        }))
        .await
        .assert_redirect();

    assert_eq!(Post::query().count().await.unwrap(), 1);
}
```
