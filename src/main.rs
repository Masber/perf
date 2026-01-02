#[cfg(feature = "dhat-on")]
#[global_allocator]
static ALLOCATOR: DhatAlloc = DhatAlloc;
use dhat::{Dhat, DhatAlloc};
fn main() {

    #[cfg(feature = "dhat-on")]
    let _dhat = Dhat::start_heap_profiling();

    let mut string = "Hello, world!".to_string();

    for i in 0..1000 {

        string.insert_str(string.len(), &i.to_string());

        println!("{}", string);
    };
}
