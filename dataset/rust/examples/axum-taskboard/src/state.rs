use std::{
    collections::BTreeMap,
    sync::{Arc, RwLock},
};

use crate::{
    error::ApiError,
    model::{CreateTask, Task, TaskPage, TaskQuery, UpdateTask},
};

#[derive(Clone, Default)]
pub struct AppState {
    board: Arc<RwLock<Board>>,
}

#[derive(Default)]
struct Board {
    last_id: u64,
    tasks: BTreeMap<u64, Task>,
}

impl AppState {
    pub(crate) fn create(&self, input: CreateTask) -> Result<Task, ApiError> {
        let title = clean_title(input.title)?;
        let mut board = self.board.write().map_err(|_| ApiError::internal())?;
        let id = board
            .last_id
            .checked_add(1)
            .ok_or_else(ApiError::internal)?;
        let task = Task {
            id,
            title,
            completed: false,
        };
        board.tasks.insert(id, task.clone());
        board.last_id = id;
        Ok(task)
    }

    pub(crate) fn list(&self, query: TaskQuery) -> Result<TaskPage, ApiError> {
        let offset = query.offset.unwrap_or(0);
        let limit = query.limit.unwrap_or(20);
        if !(1..=100).contains(&limit) {
            return Err(ApiError::invalid("limit must be from 1 through 100."));
        }
        let search = query.q.unwrap_or_default().trim().to_lowercase();
        let board = self.board.read().map_err(|_| ApiError::internal())?;
        let mut page = TaskPage {
            data: Vec::new(),
            total: 0,
            offset,
            limit,
        };
        for task in board.tasks.values() {
            if query.completed.is_some_and(|value| task.completed != value)
                || (!search.is_empty() && !task.title.to_lowercase().contains(&search))
            {
                continue;
            }
            if page.total >= offset && page.data.len() < limit {
                page.data.push(task.clone());
            }
            page.total += 1;
        }
        Ok(page)
    }

    pub(crate) fn get(&self, id: u64) -> Result<Task, ApiError> {
        self.board
            .read()
            .map_err(|_| ApiError::internal())?
            .tasks
            .get(&id)
            .cloned()
            .ok_or_else(|| ApiError::missing(id))
    }

    pub(crate) fn update(&self, id: u64, input: UpdateTask) -> Result<Task, ApiError> {
        if input.title.is_none() && input.completed.is_none() {
            return Err(ApiError::invalid("Send a title or completed field."));
        }
        let title = input.title.map(clean_title).transpose()?;
        let mut board = self.board.write().map_err(|_| ApiError::internal())?;
        let task = board
            .tasks
            .get_mut(&id)
            .ok_or_else(|| ApiError::missing(id))?;
        if let Some(title) = title {
            task.title = title;
        }
        if let Some(completed) = input.completed {
            task.completed = completed;
        }
        Ok(task.clone())
    }

    pub(crate) fn delete(&self, id: u64) -> Result<(), ApiError> {
        self.board
            .write()
            .map_err(|_| ApiError::internal())?
            .tasks
            .remove(&id)
            .map(|_| ())
            .ok_or_else(|| ApiError::missing(id))
    }
}

fn clean_title(title: String) -> Result<String, ApiError> {
    let title = title.trim();
    if title.is_empty() || title.chars().count() > 120 {
        return Err(ApiError::invalid(
            "title must contain from 1 through 120 characters.",
        ));
    }
    Ok(title.to_owned())
}
