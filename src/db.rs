//! Database pool initialisation, migration runner, and repository functions.

use chrono::Utc;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::error::AppError;
use crate::models::{CreateTodo, Todo, UpdateTodo};

/// Initialise a [`SqlitePool`] connected to `db_url`.
///
/// Use `"sqlite::memory:"` for tests.
pub async fn init_pool(db_url: &str) -> Result<SqlitePool, sqlx::Error> {
    SqlitePool::connect(db_url).await
}

/// Run embedded SQLite migrations against `pool`.
pub async fn run_migrations(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"CREATE TABLE IF NOT EXISTS todos (
            id TEXT PRIMARY KEY NOT NULL,
            title TEXT NOT NULL,
            description TEXT,
            completed INTEGER NOT NULL DEFAULT 0,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        )"#,
    )
    .execute(pool)
    .await?;
    Ok(())
}

/// Insert a new [`Todo`] into the database.
///
/// # Errors
/// - [`AppError::BadRequest`] when `payload.title` is empty.
/// - [`AppError::Database`] on any SQLx error.
pub async fn create_todo(pool: &SqlitePool, payload: CreateTodo) -> Result<Todo, AppError> {
    if payload.title.trim().is_empty() {
        return Err(AppError::BadRequest("Title is required".to_string()));
    }

    let id = Uuid::new_v4();
    let id_str = id.to_string();
    let now = Utc::now().to_rfc3339();
    let completed: i64 = 0;

    sqlx::query(
        r#"
        INSERT INTO todos (id, title, description, completed, created_at, updated_at)
        VALUES (?1, ?2, ?3, ?4, ?5, ?6)
        "#,
    )
    .bind(&id_str)
    .bind(&payload.title)
    .bind(&payload.description)
    .bind(completed)
    .bind(&now)
    .bind(&now)
    .execute(pool)
    .await
    .map_err(AppError::Database)?;

    Ok(Todo {
        id,
        title: payload.title,
        description: payload.description,
        completed: false,
        created_at: now.clone(),
        updated_at: now,
    })
}

/// Retrieve all todos ordered by `created_at` ascending.
pub async fn list_todos(pool: &SqlitePool) -> Result<Vec<Todo>, AppError> {
    let rows = sqlx::query_as::<_, (String, String, Option<String>, i64, String, String)>(
        r#"SELECT id, title, description, completed, created_at, updated_at FROM todos ORDER BY created_at ASC"#,
    )
    .fetch_all(pool)
    .await
    .map_err(AppError::Database)?;

    let todos = rows
        .into_iter()
        .map(|(id, title, description, completed, created_at, updated_at)| {
            Ok(Todo {
                id: Uuid::parse_str(&id)
                    .map_err(|_| AppError::Internal("Invalid UUID in database".to_string()))?,
                title,
                description,
                completed: completed != 0,
                created_at,
                updated_at,
            })
        })
        .collect::<Result<Vec<Todo>, AppError>>()?;

    Ok(todos)
}

/// Retrieve a single todo by its UUID, returning `None` if not found.
pub async fn get_todo_by_id(pool: &SqlitePool, id: Uuid) -> Result<Option<Todo>, AppError> {
    let id_str = id.to_string();

    let row = sqlx::query_as::<_, (String, String, Option<String>, i64, String, String)>(
        r#"SELECT id, title, description, completed, created_at, updated_at FROM todos WHERE id = ?1"#,
    )
    .bind(&id_str)
    .fetch_optional(pool)
    .await
    .map_err(AppError::Database)?;

    match row {
        None => Ok(None),
        Some((id, title, description, completed, created_at, updated_at)) => {
            let todo = Todo {
                id: Uuid::parse_str(&id)
                    .map_err(|_| AppError::Internal("Invalid UUID in database".to_string()))?,
                title,
                description,
                completed: completed != 0,
                created_at,
                updated_at,
            };
            Ok(Some(todo))
        }
    }
}

/// Update an existing todo, applying only the fields present in `payload`.
///
/// # Errors
/// - [`AppError::NotFound`] if `id` does not exist.
/// - [`AppError::BadRequest`] if the new title is an empty string.
/// - [`AppError::Database`] on SQLx errors.
pub async fn update_todo(
    pool: &SqlitePool,
    id: Uuid,
    payload: UpdateTodo,
) -> Result<Todo, AppError> {
    // Validate new title if provided
    if let Some(ref t) = payload.title {
        if t.trim().is_empty() {
            return Err(AppError::BadRequest("Title is required".to_string()));
        }
    }

    // Fetch existing record
    let existing = get_todo_by_id(pool, id)
        .await?
        .ok_or_else(|| AppError::NotFound("Todo not found".to_string()))?;

    let new_title = payload.title.unwrap_or(existing.title);
    let new_description = payload.description.or(existing.description);
    let new_completed = payload.completed.unwrap_or(existing.completed);
    let new_completed_int: i64 = if new_completed { 1 } else { 0 };
    let now = Utc::now().to_rfc3339();
    let id_str = id.to_string();

    sqlx::query(
        r#"
        UPDATE todos
        SET title = ?1, description = ?2, completed = ?3, updated_at = ?4
        WHERE id = ?5
        "#,
    )
    .bind(&new_title)
    .bind(&new_description)
    .bind(new_completed_int)
    .bind(&now)
    .bind(&id_str)
    .execute(pool)
    .await
    .map_err(AppError::Database)?;

    Ok(Todo {
        id,
        title: new_title,
        description: new_description,
        completed: new_completed,
        created_at: existing.created_at,
        updated_at: now,
    })
}

/// Delete a todo by its UUID.
///
/// # Errors
/// - [`AppError::NotFound`] if the todo does not exist.
/// - [`AppError::Database`] on SQLx errors.
pub async fn delete_todo(pool: &SqlitePool, id: Uuid) -> Result<(), AppError> {
    let id_str = id.to_string();

    let result = sqlx::query("DELETE FROM todos WHERE id = ?1")
        .bind(&id_str)
        .execute(pool)
        .await
        .map_err(AppError::Database)?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Todo not found".to_string()));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{CreateTodo, UpdateTodo};

    async fn setup_pool() -> SqlitePool {
        let pool = init_pool("sqlite::memory:").await.unwrap();
        run_migrations(&pool).await.unwrap();
        pool
    }

    #[tokio::test]
    async fn test_db_create_todo_happy_path() {
        let pool = setup_pool().await;
        let payload = CreateTodo {
            title: "Test Todo".to_string(),
            description: Some("A description".to_string()),
        };
        let todo = create_todo(&pool, payload).await.unwrap();
        assert_eq!(todo.title, "Test Todo");
        assert_eq!(todo.description, Some("A description".to_string()));
        assert!(!todo.completed);
        assert!(!todo.created_at.is_empty());
        assert!(!todo.updated_at.is_empty());
    }

    #[tokio::test]
    async fn test_db_create_todo_without_description() {
        let pool = setup_pool().await;
        let payload = CreateTodo {
            title: "No desc".to_string(),
            description: None,
        };
        let todo = create_todo(&pool, payload).await.unwrap();
        assert!(todo.description.is_none());
    }

    #[tokio::test]
    async fn test_db_list_todos_empty() {
        let pool = setup_pool().await;
        let todos = list_todos(&pool).await.unwrap();
        assert!(todos.is_empty());
    }

    #[tokio::test]
    async fn test_db_list_todos_multiple() {
        let pool = setup_pool().await;
        for i in 0..3 {
            create_todo(
                &pool,
                CreateTodo {
                    title: format!("Todo {}", i),
                    description: None,
                },
            )
            .await
            .unwrap();
        }
        let todos = list_todos(&pool).await.unwrap();
        assert_eq!(todos.len(), 3);
    }

    #[tokio::test]
    async fn test_db_get_todo_by_id_exists() {
        let pool = setup_pool().await;
        let created = create_todo(
            &pool,
            CreateTodo {
                title: "Find me".to_string(),
                description: None,
            },
        )
        .await
        .unwrap();

        let found = get_todo_by_id(&pool, created.id).await.unwrap();
        assert!(found.is_some());
        assert_eq!(found.unwrap().id, created.id);
    }

    #[tokio::test]
    async fn test_db_get_todo_by_id_not_found() {
        let pool = setup_pool().await;
        let random_id = Uuid::new_v4();
        let result = get_todo_by_id(&pool, random_id).await.unwrap();
        assert!(result.is_none());
    }

    #[tokio::test]
    async fn test_db_update_todo_all_fields() {
        let pool = setup_pool().await;
        let created = create_todo(
            &pool,
            CreateTodo {
                title: "Original".to_string(),
                description: None,
            },
        )
        .await
        .unwrap();

        // small sleep to ensure updated_at differs
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;

        let payload = UpdateTodo {
            title: Some("Updated".to_string()),
            description: Some("New desc".to_string()),
            completed: Some(true),
        };

        let updated = update_todo(&pool, created.id, payload).await.unwrap();
        assert_eq!(updated.title, "Updated");
        assert_eq!(updated.description, Some("New desc".to_string()));
        assert!(updated.completed);
        assert_ne!(updated.updated_at, created.updated_at);
    }

    #[tokio::test]
    async fn test_db_update_todo_partial_only_completed() {
        let pool = setup_pool().await;
        let created = create_todo(
            &pool,
            CreateTodo {
                title: "Original".to_string(),
                description: None,
            },
        )
        .await
        .unwrap();

        let payload = UpdateTodo {
            title: None,
            description: None,
            completed: Some(true),
        };

        let updated = update_todo(&pool, created.id, payload).await.unwrap();
        assert_eq!(updated.title, "Original");
        assert!(updated.completed);
    }

    #[tokio::test]
    async fn test_db_update_todo_not_found() {
        let pool = setup_pool().await;
        let random_id = Uuid::new_v4();
        let payload = UpdateTodo {
            title: Some("X".to_string()),
            description: None,
            completed: None,
        };
        let result = update_todo(&pool, random_id, payload).await;
        assert!(matches!(result, Err(AppError::NotFound(_))));
    }

    #[tokio::test]
    async fn test_db_delete_todo_success() {
        let pool = setup_pool().await;
        let created = create_todo(
            &pool,
            CreateTodo {
                title: "Delete me".to_string(),
                description: None,
            },
        )
        .await
        .unwrap();

        delete_todo(&pool, created.id).await.unwrap();
        let found = get_todo_by_id(&pool, created.id).await.unwrap();
        assert!(found.is_none());
    }

    // Error handling tests
    #[tokio::test]
    async fn test_error_database_variant_triggered() {
        let result =
            init_pool("sqlite:///nonexistent/path/that/does/not/exist/db.sqlite").await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_error_not_found_variant_from_db_delete() {
        let pool = setup_pool().await;
        let random_id = Uuid::new_v4();
        let result = delete_todo(&pool, random_id).await;
        assert!(matches!(result, Err(AppError::NotFound(_))));
    }

    #[tokio::test]
    async fn test_error_bad_request_empty_title() {
        let pool = setup_pool().await;
        let payload = CreateTodo {
            title: "".to_string(),
            description: None,
        };
        let result = create_todo(&pool, payload).await;
        assert!(matches!(result, Err(AppError::BadRequest(_))));
    }
}