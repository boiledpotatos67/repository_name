use spud::{block_on::block_on, executor::Tasks, time::Time};
use std::time::Duration;

fn main() {
    let value = block_on(async { 1 + 2 });
    println!("{value}");

    let something = Time::new(Duration::from_millis(500));
    let time = std::time::Instant::now();
    block_on(async { something.await });
    println!("elaped : {:?}", time.elapsed());

    let mut tasks = Tasks::new();
    let mut task_1 = Tasks::new();

    Tasks::spawn(&mut tasks, async { println!("print 1") });
    Tasks::spawn(&mut tasks, async { println!("print 2") });
    Tasks::spawn(&mut tasks, async { println!("print 3") });
    Tasks::spawn(&mut tasks, async {
        let something_1 = Time::new(Duration::from_millis(1000));
        something_1.await;
        println!("print 4");
    });

    Tasks::run(&mut tasks);
    Tasks::run(&mut task_1);

    let mut tasks = Tasks::new();
    let start = std::time::Instant::now();

    for _ in 0..1000 {
        Tasks::spawn(&mut tasks, async move {
            Time::new(Duration::from_millis(1000)).await;
        });
    }

    Tasks::run(&mut tasks);
    println!("elapsed time: {:?}", start.elapsed());

    let mut tasks = Tasks::new();
    let handle = Tasks::spawn(&mut tasks, async { 2 + 3 });
    Tasks::run(&mut tasks);
    println!("{:?}", handle.take());

    // let mut tasks = Tasks::new();
    // let mut handles = Vec::new();

    // for i in 1..=10 {
    // let handle = Tasks::spawn(&mut tasks, async move { i });
    // handles.push(handle);
    // }

    // Tasks::spawn(&mut tasks, async move {
    // let mut sum = 0;
    // for handle in handles {
    // sum += handle.await;
    // }
    // println!("sum: {}", sum);
    // });

    // Tasks::run(&mut tasks);

    let mut tasks = Tasks::new();
    let mut handles = Vec::new();

    for i in 1..=10 {
        let handle = Tasks::spawn(&mut tasks, async move {
            Time::new(Duration::from_millis(100)).await;
            i
        });

        handles.push(handle);
    }

    Tasks::spawn(&mut tasks, async move {
        let mut sum = 0;

        for handle in handles {
            sum += handle.await;
        }

        println!("sum: {}", sum);
    });

    Tasks::run(&mut tasks);
}
