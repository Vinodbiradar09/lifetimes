use core::str;

fn main() {
    println!("Hello, world!");
    // let d = dangaling();
    // println!("the d is {}" , d);

    // another example of the dangaling references
    // let r; // the r is created here 

    // {
    //     let x = 5; // the x is created here 
    //     r = &x; // when we assign the x value to r the reference is moved to r and at the end of the scope the x is dropped and the data in the reference just cleared out 
    // } // the value of the x is dropped here 

    // println!("the r is {}" , r); // here we can't access the r because the rust complier won't allow to complie it becoz were are holding the dangaling reference 


    // how rust complier track the lifetimes of the programs 

//     fn main() {
//     let r;                // ---------+-- 'a // here the r's is created 
//                           //          |
//     {                     //          |
//         let x = 5;        // -+-- 'b  | // here the b is created 
//         r = &x;           //  |       |
//     }                     // -+       |    // here the b is dropped 
//                           //          |
//     println!("r: {r}");   //          |
// }                         // ---------+ // here the r is dropped 
// here we are holding the reference of x which is small lived compare to r lived this why rust throws the error

// how rust tracks here we annotated the lifetime of the r is 'a and the lifetime of x is 'b as we see the inner block 'b is much smaller that the outer block 'a at compile time rust compares the size of two lifetimes , The program is rejected because 'b is shorter than 'a:


// example 

let s1: String = String::from("Piyush");
let s2: String = String::from("Piyush garg");

// let l = longest(&s1, &s2);
// println!("the l is {}" , l);

let l = longest_with_lifetimes(&s1, &s2);
println!("the l is {}" , l);


let s3 = String::from("Harkirat");
let result: &str;

// {
//     let s4 = String::from("Harkirat singh");
//     result = longest_with_lifetimes(&s3, &s4); // here the s4 does not live long enough as s3 if the s4 is returned means the y will be returned from the longest_with_lifetimes function now the result holds the reference of the s4 which will be invalid in after the scope it throw's the error 
// }

// println!("the result is : {}" , result);

} // and scope of the r is ends here 

// fn longest(x : &str , y : &str)-> &str{ // here we need to specify the lifetime
//     if x.len() > y.len() {
//         return  x;
//     }
//     y
// }

fn longest_with_lifetimes<'a>( x : &'a str , y : &'a str) -> &'a str{ // here we specified the lifetimes we are telling that the x and y parameters shares the same lifetime and returns the a lifetime 

    // we are telling that the returned reference is valid as the both parameters are valid 
    if x.len() > y.len() {
        return x
    }

    y
} // when we specify the 'a it refers to the smallest lifetimes it ensures that the smallest lifetimes must be valid to use then only it complies 
// you might think this program is right why it is showing the error we are just giving the reference and taking the reference back that's it right 

// there is a major error what is the error 
// the complier won't know the lifetime of the x and y we are saying that the x takes the reference of &str and y takes the reference of the &str and we are returing the &str based on the logic which is dynamic the function can return anything right it may return the x or y if the x is returned it won't knows the lifetime of x and if y returns it won't know the lifetime of y what if the y is short lived then x what if the value returned is dangaling reference becoz y might be cleared 



// fn dangaling() -> &String{
//     let s = String::from("This is a dangaling references");
//     &s // here it throws the error that we can't return the reference instead of it give the ownership to it becoz if we send the reference then the s variable goes out of scope and the variables is dropped and value is dropped here 
//     // s // it will not give any error becoz the when we call this function the value will be moved here at this line that goes to ownership to d now the s becomes invalid variable 
// } // this is about the dangaling reference here rust won't allow us to compile the code only 

// today we will discuss about the lifetimes in detail 
// what are the lifetimes and why we need to use the lifetimes 

// okay first we will discuss about the lifetimes what are they 

// dangaling reference have you heard of dangaling references 
// when we try to return the variable reference in function the scope of the variable ends } when the scope of the variable ends then the value is dropped now it points to the empty references a dangaling references to solve this problem we need to specify the lifetimes 

// lifetimes ensures that references are valid as long as we need to be 

// why lifetimes are required by specifying the lifetime we ensures that we tell the complier that the variable will be valid till we need 

// a lifetime is a complie time annoatation's that describes how the long reference is valid the rust borrow checker uses lifetimes to guarentee you never have a dangaling references 


// there are some rule of thumb 
// if the data is created inside the function return it as ownership you can't send the reference's using lifetimes also we can't send 
// if the data comes from the outside functions returns a reference with lifetimes tied into input 
// If the data is global or constant → return a 'static reference.





// example 

// fn main(){
//     let result_1;
//     let result_2;

//     let s1 = String::from("vinod"); // s1 created here 
//     let s2 = String::from("vinod biradar"); s2 created here 
//     let s3 = String::from("Harkirat"); s3 created here 

//     {
//         let s4 = String::from("harkirat singh"); s4 created here 
//         result_2 = longest_new(&s3, &s4);
//     } s4 ends here 
//     result_1 = longest_new(&s1, &s2);
//     println!("the result 1 is {}" , result_1);
//     println!("the result 2 is {}" , result_2);
// }

// for the s3 and s4 case here the s4 lives short the lifetime of the s4 is short compare to s3 so return lifetime is short as s4 but here we are assigning the s4 reference to the result_2 after the scope ends the s4 value will be dropped and the address contains no data this is called dangaling references 

// fn longest_new<'a>( x : &'a str , y : &'a str) -> &'a str{ // here we are telling that the x and y parameters are valid as the smallest lifetime for s1 and s2 , s2 is the smallest and return we are telling the lifetime is valid as both parameter valid 
//     if x.len() > y.len() {
//        return x
//     }
//     y
// }


// three golden rules of the lifetimes 

// rule 1 := the complier assigns a lifetime parameter to each input parameters a function with one parameter get's one lifetime and a function with 2 input parameters get's two lifetime parameter's and so on 

fn rule_1<'a , 'b>(parameter_1 : &'a str , parameter_2: & 'b str) -> &'a str{ // suppose this function has takes two parameters 

    parameter_1 // here the function accepts two parameter so the rust compiler automatically gives us the two lifetime parameters 
}

// rule 2 := if there is one input lifetime parameter then the output lifetime will be same as the input lifetime parameter

fn rule_2<'a>(parameter : &'a str)-> &'a str{ // here the lifetime of the returning value is same as the lifetime of the parameter 'a 
    parameter
}

// rule 3 := if there is multiple input lifetime parameters and one of them is &self or &mut self then the output lifetime will be same as these &self and &mut self becoz it is a method 

// struct MyStruct <'a> {
//     value : &'a str,
// }

// impl <'a> MyStruct <'a> { like this we annotate the lifetimes in the structs 
//     fn dosomething( &self , username : String , age : u8) -> &str{
//         // here we have &self or &mut self the lifetime of this &self will be same of the returing value's lifetime 
//     }
// }

// one more lifetime we need to be discussed that is static lifetimes

// fn main(){
//     let s1: &'static str = "vinod";
//     let result;

//     {
//         let s2 : &'static str = "vinod biradar";
//         result = longest_static(s1 , s2);
//     }
//     println!("the result is : {}" , result); // here this will not throw any error becoz the str does not lives in the stack or heap memory it leaves in the binary of the program so it will be valid 
// the text of this string is stored in the binary of the program which will be always available 
// }

// fn longest_static<'a>(x : &'a str , y : & 'a str) -> &'a str{
//     if x.len() > y.len() {
//         return  x
//     } else {
//         y
//     }
// }



// #[derive(Debug)]
// struct Highlight<'a> {
//     text : &'a str,
// }

// fn main() {
//   let s1 = String::from("harkirat"); // for s1 'a is created here 
//   let s2 = String::from("harikirat singh"); // for s2 'b is created here 
//   let l = longest(&s1 , &s2);

//   println!("the l is {}" , l);

//   let s3 = String::from("vinod");
//   let result_2 : &str;

//   {
//     let s4 = String::from("vinod biradar");
//     let res = longest_dies(&s3 , &s4);
//     // result_2 = longest_dies(&s3 , &s4); // here the s4 is the shortest lifetime and the 'a takes this lifetime whenver the y is returned it is s4 the s4 scope ends here and the variable result_2 holds the dangaling references 
//     println!("the res is : {}" , res);
//   }
// //   println!("the result-2 is : {}" , result_2);

//   let word: String = String::from("Hello world");
//   let ch: &str = first_char(&word);
//   println!("the ch is {}" , ch);

//   let novel: String = String::from("Rust makes the lifetimes safe");
//   let first: Highlight<'_> = Highlight{
//     text : &novel[0..4],
//   };
//   println!("the first is {:?}" , first.text);
  
//   let sec: &str; 
//   {
//     let novel_2 = String::from("Rust is memory safe lang"); // here we are creating the novel_2 variable
//     let second: Highlight<'_> = Highlight{
//         text : &novel_2[0..4],
//     };
//     sec = second.text; // we are putting the references of Rust to the sec after that the novel_2 dropped 
//     println!("the sec is : {}" , sec);
//   } // ends here 

// //   println!("the sec is : {}" , sec); // so here we can't use the sec becoz it points to the dangaling references 

//  boook_fun();
//    let config = Config{
//         key : "db_url",
//         value : "localhost://5432",
//     };

//    let c =  get_value(&config);
//    println!("the c is : {}" , c);

//    let log1 = String::from("System starting");
//    let log2 = String::from("System running");

//     let system = choose_system(&log1, &log2);
//     println!("the system is {}" , system);

//     let name = String::from("Shambavi");
//     let bio = String::from("ghosted");

//     let person = Person {
//         name : &name,
//         bio : &bio
//     };

//     println!("the person name is {} and bio is {}" , person.name , person.get_bio());

//     let db_result = String::from("User Data from DB");

//     let cache = Cache{
//         data : &db_result,
//     };
//     println!("the cache is {}" , cache.get_data());
// }

// // we will learn the lifetimes examples 

// // example 1

// // here based on the logic we are returning the reference but the problem is rust when we return the reference the rust does not knows the lifetimes of the two parameters so we need to specify the lifetimes for it why it forces us to mention the lifetimes becoz rust complier tell us not get the dangaling references so we need to specify the lifetimes for both parameters and specify the lifetimes for the return type
// fn longest<'a>( x : &'a str , y : &'a str) -> &'a str{
//     if x.len() > y.len(){
//         return x
//     }
//     y
// }// here we are telling that the rust complier the lifetime of the two parameter is 'a and the return type of the lifetime is also tick 'a this ensures the rust does not returns the dangaling references 


// // example 2 
// // reference dies to early 

// fn longest_dies<'a>( x : &'a str , y : &'a str) -> &'a str{
//     if x.len() > y.len(){
//         return x;
//     }
//     y
// }

// // exmaple 3 Functions with one input reference
// fn first_char<'a>( c : &'a str) -> &'a str{
//     &c[0..1]
// }



// // example 4 structs holding the references 

// // exmple 5 Lifetime in methods with structs


// struct Book <'a>{
//     title : &'a str
// }

// impl<'a> Book<'a> { // to add the lifetimes to the Book impl we need to do impl<'a> Book<'a> {}
//     fn get_title(&self) -> &'a str{
//         self.title
//     }
// }

// fn boook_fun(){
//     let book_name: String = String::from("The Rust Book");
//     let book = Book{
//         title : &book_name,
//     };

//    println!("the title is {}" , book.get_title());
// }

// // three rules of the lifetimes 
// // first rule the rust complier automatically infer's the number of lifetimes based the complier assigns the one lifetime to one parameter 
// // the function with one parameter get's one lifetime and the function with two parameters get's two lifetime's

// // fn rule_1<'a , 'b>(x : &'a str , y : &'b str){
// // here the function has two parameters it get's two lifetimes 
// // }

// // second rule if there one input parameter then the lifetimes of the output is same as the lifetime of the input parameter
// // if there is one input lifetime it's assigned to all output lifetimes 

// // fn bar(x: &str) -> &str;  
// // // becomes fn bar<'a>(x: &'a str) -> &'a str

// // third rule if there are multiple input parameter's and one of them is &self and &mut self so the lifetime of the output will be same lifetime of the &self or &mut self 
// // if there are multiple input lifetimes but one of them is &self and &mut self then these lifetimes is assigned to all output lifetimes 

// // impl MyStruct {
// //     fn baz(&self, x: &str) -> &str; 
// //     // becomes fn baz<'a, 'b>(&'a self, x: &'b str) -> &'a str
// // }


// // example 6 

// struct Config<'a> {
//     key : &'a str,
//     value : &'a str
// }

// fn get_value<'a>(cfg :&'a Config<'a>) -> &'a str{
//     cfg.value
// } 


// // example 7 

// fn choose_system<'a , 'b>( x : &'a str , y : &'b str)->&'a str{
//     x
// }


// // example 8 
// struct Person <'a> {
//     name : &'a str,
//     bio : &'a str,
// }

// impl<'a> Person <'a> {
//     fn get_bio(&self)-> &'a str{
//         self.bio
//     }
// }

// // example 9 

// struct Cache<'a> {
//     data : &'a str,
// }

// impl<'a>Cache<'a>{
//     fn get_data(&self) ->&'a str{
//         self.data
//     }
// }