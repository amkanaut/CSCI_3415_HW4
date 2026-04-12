# CSCI_3415_HW4
## Q1
### 1. How does the new language handle variable memory allocation, and what impact does this have on performance and memory safety?
Explain whether memory is managed manually, with garbage collection, or using ownership models (e.g., Rust). Discuss how this influences memory leaks, dangling pointers, and runtime efficiency.

    Answer: Rust uses the Ownership model for both memory allocation and garbage collection. For memory allocation, the ownership model checks a set of rules at compile time. It also does not require a Garbage Collector, or to manually free memory. 

    The set of rules mentioned above are as follows, first ownership assigns each value with a variable called 'owner'. The next rule is that each value can only have one owner at a time and the third rule, when an owner is out of scope it gets freed from memory. This is how it automaitcally allocates memory. 

    For variable allocation the default data structure used is the stack and for dynamic memory a heap is used. In detail, the global allocator is what manages the memory telling it to free it when its out of scope. 

    Lack of garbage collection means that it allows Rust to have zero runtime overhead for memory management because it eliminates the overhead from garbage collection. 

    Rust also checks the ownership rules during compilation which benefits runtime performance and memory safety by moving that responsibility to the compiler. 

    Unlike traditional garbage collection, Rust reclaims memory in O(1) runtime rather than waiting for a garbage collection cycle. 

    Dangling pointer arent an issue in Rust because of the ownership rules and compile time checks. A dangling pointer error wouldn't allow the program to compile. The ownership rules also prevent accidental memory leaks as memory is instantly deallocated. 



### 2. Describe the language’s approach to type systems and type binding time. Is the language statically or dynamically typed, and how does that affect error detection and program flexibility? Compare compile-time vs. run-time type checking in the language. Provide an example where this typing strategy helps or hinders software reliability. In addition, explain how the language uses the typing approach with a few representative examples.

    Answer: Rust is statically typed, all variables must be known at compile-time. It is also strongly typed, which means it does not perform coercion. 

    Binding happens during compilation, meaning variables are mapped to a type and memory location before the program runs. 

    Like most of Rusts rules, errors are caught during compile-time. For flexibility, Rust uses Type Inference meaning you don't have to strictly declare the type of variables. 




### 3. How does the language manage variable scope and lifetime—particularly for local, global, and any other static or non-local variables, if any? Discuss how the language determines when and where a variable is accessible and when/where it is destroyed. Use examples involving recursion or closures (if supported) to illustrate the behavior.

    Answer: Local variables are lexically scoped, only accessible within a {} block. A variable is created when it is declared. A special thing about Rust is the variable is destroyed when the {} block of code ends, and it is instantly freed. 

    Global and Static variables: Consts are inlined directly into the instructions of the program, and does not have a fixed location in memory, unlike typical variables allowing them to be globally accessed. 

    Static variables also have a static lifetime, where it lives for the duration of the program. There are 3 types of closures in Rust. 
    1. Borrowing - Acts as a temporary peek into the variables
    2. Mutable Borrowing - This can change the variable
    3. Moving - Transfer ownership to the closures scope, takes the variable and pulls it into a scope

    An example of 'move' keyword:

    fn main() {
    let data = vec![1, 2, 3];

    let handle = std::thread::spawn(move || {
        // 'data' was moved into the closure's scope.
        // It will now be destroyed when the THREAD finishes,
        // not when main() finishes.
        println!("{:?}", data);
    });

    handle.join().unwrap();

    Rust creates a new stack whenever a function calls itself, so if a recursion is too deep it causes stack overflow and that is why a loop is preferred over recursions.

### 4. What are the subprogram calling conventions in the language? How are parameters passed (by value, by reference, etc.), and how does the return mechanism work? Explain how function/procedure calls are structured, especially regarding stack frames, scope, and parameter passing. Highlight whether the language supports features like default arguments, variadic functions, or first-class functions, ... .

    Answer: In Rust paramters can be passed by moving(transfering ownership), copying, referencing and passing pointers. Functions calls create stack frames and the return keyword can be used for early returns inside a function. It is also practices implicit returns meaning the last line of a function is the return value. 

    Rust does support first class functions, functions can pass as arguments, return other functions and have variables stored within it. 

    Default arguments are not supported in Rust, nor does it support variadic functions. 

### 5. Identify any unique or innovative features that are very specific to the language and explain how they affect the way programmers write and structure code. This could be something like pattern matching, type inference, ownership and borrowing, concurrency models, or metaprogramming. Describe how it differs from traditional languages and its potential advantages or trade-offs.

    Answer: Rusts innovations include features such as algebraic data types like enums, pattern matching, improved concurrency, and notably borrow checking. 

    Borrow checking allows memory safety to be the compiler responsbility unlike languages such as C/C++ which make it the engineers responsibility to manage memory safety. 

    Another innovative feature is their use of Enums, unlike a typical enum that only holds a list of integers, in Rust they are Sum Types that can carry data. Enums in Rust can carry different types within the same branch, this is done with match statements. 

    Concurrency is improved due to Rusts ownership rules and thread safe traits such as 'send' or 'sync' keywords. Rust checks data race conditions at compile time which make race conditions avoidable before compile. In Java, race conditions are debugged at runtime. 

### Instructions for running: 

cargo run -- socialsent.csv