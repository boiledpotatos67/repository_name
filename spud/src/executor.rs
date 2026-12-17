use std::{
    collections::HashMap, 
    pin::Pin, 
    sync::{Arc, mpsc::{Receiver, Sender}}, 
    task::{Context, Poll, Wake, Waker}, 
};

pub struct Tasks {
    // tasks: VecDeque<Pin<Box<dyn Future<Output = ()> + Send>>>,
    waiting_tasks : HashMap<usize,Pin<Box<dyn Future<Output = ()> + Send>>>,
    task_id : usize,
    sender : Sender<usize>,
    receiver : Receiver<usize>,
}

struct TasksWaker{
    sender_clone : Sender<usize>,
    task_id : usize,
}

impl Wake for TasksWaker {
    fn wake(self: std::sync::Arc<Self>) {
        self.sender_clone.send(self.task_id).unwrap();
    }
    fn wake_by_ref(self: &std::sync::Arc<Self>) {
        self.sender_clone.send(self.task_id).unwrap();
    }
}

impl Tasks {
    pub fn new() -> Self {
        let (tx, rx) = std::sync::mpsc::channel();
        Tasks {
            waiting_tasks : HashMap::new(),
            task_id : 0,
            sender : tx,
            receiver : rx
        }
    }

    pub fn spawn<F: Future<Output = ()> + Send + 'static>(&mut self, future: F) {
        let singnature = Box::pin(future);
        // self.tasks.push_back(singnature);
        self.task_id += 1;
        self.waiting_tasks.insert(self.task_id, singnature);
        self.sender.send(self.task_id).unwrap();
    }

    pub fn run(&mut self) {
        if self.waiting_tasks.is_empty() {
            return;
        }
        while let Ok(task_id) = self.receiver.recv() {
            if let Some(task) = self.waiting_tasks.get_mut(&task_id){
                let taskwaker = Waker::from(
                    Arc::new(TasksWaker {
                        sender_clone : self.sender.clone(),
                        task_id
                    })
                 );
                let mut context = Context::from_waker(&taskwaker);

                match task.as_mut().poll(&mut context) {
                    Poll::Ready(value) => {
                        self.waiting_tasks.remove(&task_id);
                        if self.waiting_tasks.is_empty(){ return;}
                        value
                    }
                    Poll::Pending => ()
                }
                         
            }  
        }
    }
}
