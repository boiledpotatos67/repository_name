use std::{
    collections::HashMap,
    future::Future,
    pin::Pin,
    sync::{
        Arc, Mutex,
        mpsc::{Receiver, Sender},
    },
    task::{Context, Poll, Wake, Waker},
};

struct TaskResult<T> {
    value: Option<T>,
    waker: Option<Waker>,
}

pub struct Handle<T> {
    result: Arc<Mutex<TaskResult<T>>>,
}

impl<T> Handle<T> {
    pub fn take(&self) -> Option<T> {
        self.result.lock().unwrap().value.take()
    }
}

impl<T> Future for Handle<T> {
    type Output = T;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let mut result = self.result.lock().unwrap();

        if let Some(value) = result.value.take() {
            Poll::Ready(value)
        } else {
            result.waker = Some(cx.waker().clone());
            Poll::Pending
        }
    }
}

struct TasksWaker {
    sender_clone: Sender<usize>,
    task_id: usize,
}

impl Wake for TasksWaker {
    fn wake(self: Arc<Self>) {
        let _ = self.sender_clone.send(self.task_id);
    }

    fn wake_by_ref(self: &Arc<Self>) {
        let _ = self.sender_clone.send(self.task_id);
    }
}

pub struct Tasks {
    waiting_tasks: HashMap<usize, Pin<Box<dyn Future<Output = ()> + Send>>>,
    task_id: usize,
    sender: Sender<usize>,
    receiver: Receiver<usize>,
}

impl Tasks {
    pub fn new() -> Self {
        let (tx, rx) = std::sync::mpsc::channel();

        Tasks {
            waiting_tasks: HashMap::new(),
            task_id: 0,
            sender: tx,
            receiver: rx,
        }
    }

    pub fn spawn<F, T>(&mut self, future: F) -> Handle<T>
    where
        F: Future<Output = T> + Send + 'static,
        T: Send + 'static,
    {
        let result = Arc::new(Mutex::new(TaskResult {
            value: None,
            waker: None,
        }));

        let result_clone = result.clone();

        let wrapped_future = async move {
            let value = future.await;

            let waker = {
                let mut result = result_clone.lock().unwrap();

                result.value = Some(value);
                result.waker.take()
            };

            if let Some(waker) = waker {
                waker.wake();
            }
        };

        self.task_id += 1;

        self.waiting_tasks
            .insert(self.task_id, Box::pin(wrapped_future));

        self.sender.send(self.task_id).unwrap();

        Handle { result }
    }

    pub fn run(&mut self) {
        if self.waiting_tasks.is_empty() {
            return;
        }

        while let Ok(task_id) = self.receiver.recv() {
            let mut completed = false;

            if let Some(task) = self.waiting_tasks.get_mut(&task_id) {
                let task_waker = Waker::from(Arc::new(TasksWaker {
                    sender_clone: self.sender.clone(),
                    task_id,
                }));

                let mut context = Context::from_waker(&task_waker);

                match task.as_mut().poll(&mut context) {
                    Poll::Ready(()) => {
                        completed = true;
                    }
                    Poll::Pending => {}
                }
            }

            if completed {
                self.waiting_tasks.remove(&task_id);

                if self.waiting_tasks.is_empty() {
                    return;
                }
            }
        }
    }
}
