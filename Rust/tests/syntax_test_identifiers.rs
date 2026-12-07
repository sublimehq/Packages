// SYNTAX TEST "Packages/Rust/Rust.sublime-syntax"

let line = Cow::from(x);
//         ^^^^^^^^^ meta.path
//         ^^^ storage.type
//            ^^ punctuation.accessor
//              ^^^^ variable.function
//                  ^^^ meta.group
//                  ^ punctuation.section.group.begin


buffer.rope.char();
//^^^^^^^^^^^^^^ meta.path
//    ^ punctuation.accessor.dot
//         ^ punctuation.accessor.dot
//          ^^^^ variable.function
//              ^^ meta.group
//                ^ punctuation.terminator


buffer . rope . char ();
//^^^^^^^^^^^^^^^^^^ meta.path
//     ^ punctuation.accessor.dot
//            ^ punctuation.accessor.dot
//              ^^^^ variable.function
//                   ^^ meta.group
//                     ^ punctuation.terminator

path . with_a_break s.path ();
//^^^^^^^^^^^^^^^^^ meta.path
//                 ^ -meta.path
//                  ^^^^^^ meta.path

env::current_dir()
//^^^^^^^^^^^^^^ meta.path
// ^^ punctuation.accessor
//   ^^^^^^^^^^^ variable.function

let file_bytes = fs::read(&path_buf)?;
//               ^^^^^^^^ meta.path
//                 ^^ punctuation.accessor
//                   ^^^^ variable.function
//                       ^^^^^^^^^^^ meta.group
//                                  ^ keyword.operator
//                                   ^ punctuation.terminator

u8::try_from(), f64 :: from ()
// <- meta.path storage.type
 // <- meta.path storage.type
//^^^^^^^^^^ meta.path
//  ^^^^^^^^ variable.function
//          ^^^^ -meta.path
//            ^ punctuation.separator
//              ^^^^^^^^^^^ meta.path
//              ^^^ storage.type
//                  ^^ punctuation.accessor
//                     ^^^^ variable.function

Vec::with_capacity()
//^^^^^^^^^^^^^^^^ meta.path
//^ support.type
// ^^ punctuation.accessor

for x in a.union(&b) {
    //   ^^^^^^^ meta.path
    //    ^ punctuation.accessor.dot
    //     ^^^^^ variable.function
    println!("{}", x);
}

input.parse::<SnailNum>()
//    ^^^^^ variable.function.rust
//         ^^ punctuation.accessor.rust
//           ^^^^^^^^^^ meta.generic.rust
//           ^ punctuation.definition.generic.begin.rust
//            ^^^^^^^^ storage.type.rust
//                    ^ punctuation.definition.generic.end.rust
//                     ^^ meta.group.rust
//                     ^ punctuation.section.group.begin.rust
//                      ^ punctuation.section.group.end.rust

let (x, y, z) = w;
//   ^ variable.other.rust
//      ^ variable.other.rust
//         ^ variable.other.rust
//              ^ variable.other.rust

let Some(x) = test();
//  ^^^^ support.type

let BasicStruct(x) = test();
//  ^^^^^^^^^^^ storage.type

let ComplexStruct { x, y: z } = test();
//  ^^^^^^^^^^^^^ storage.type

// Turbofish function and method calls

collect::<Vec<_>>();
// <- meta.path variable.function
//^^^^^ meta.path variable.function
//     ^^ meta.path punctuation.accessor
//       ^^^^^^^^ meta.path meta.generic
//       ^ punctuation.definition.generic.begin
//        ^^^ support.type
//           ^^^ meta.generic meta.generic
//            ^ storage.type.inference
//              ^ punctuation.definition.generic.end
//               ^^ meta.group -meta.path

iter.collect::<Vec<_>>();
//   ^^^^^^^ meta.path variable.function
//          ^^ meta.path punctuation.accessor
//            ^^^^^^^^ meta.path meta.generic
//                    ^^ meta.group -meta.path

std::mem::size_of::<T>();
// <- meta.path variable.other -variable.function
//   ^^^ meta.path variable.other -variable.function
//        ^^^^^^^ meta.path variable.function
//               ^^ meta.path punctuation.accessor
//                 ^^^ meta.path meta.generic
//                    ^^ meta.group -meta.path

::std::mem::size_of::<T>();
//          ^^^^^^^ meta.path variable.function

crate::foo::<i32>();
// <- keyword.other
//     ^^^ meta.path variable.function

self::foo::<i32>();
// <- meta.path variable.language
//    ^^^ meta.path variable.function

super::foo::<i32>();
// <- keyword.other
//     ^^^ meta.path variable.function

Self::foo::<i32>();
//    ^^^ meta.path variable.function

<T as Trait>::method::<U>();
//            ^^^^^^ meta.path variable.function
//                  ^^ meta.path punctuation.accessor
//                    ^^^ meta.path meta.generic
//                       ^^ meta.group -meta.path

    foo::<>();
//  ^^^ meta.path variable.function
//     ^^ meta.path punctuation.accessor
//       ^^ meta.path meta.generic
//         ^^ meta.group -meta.path

    foo::<i32,>();
//  ^^^ meta.path variable.function

    foo::<Vec<Option<Result<i32, ()>>>>();
//  ^^^ meta.path variable.function
//       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ meta.path meta.generic
//                                     ^^ meta.group -meta.path

    foo :: < Vec < _ > > ();
//  ^^^ meta.path variable.function
//      ^^ meta.path punctuation.accessor
//         ^^^^^^^^^^^^^ meta.path meta.generic
//                      ^ -meta.generic
//                       ^^ meta.group -meta.path

    foo:: /* c1 */ <Vec<_>> /* c2 */ ();
//  ^^^ meta.path variable.function
//        ^^^^^^^^ comment.block
//                 ^^^^^^^^ meta.generic
//                          ^^^^^^^^ comment.block
//                                   ^^ meta.group -meta.path

    foo::<
//  ^^^ meta.path variable.function
//       ^ meta.path meta.generic punctuation.definition.generic.begin
        Vec<_>,
//      ^^^ meta.generic support.type
        // comment inside turbofish
//      ^^^^^^^^^^^^^^^^^^^^^^^^^^^ meta.generic comment.line.double-slash
    >();
//  ^ meta.generic punctuation.definition.generic.end
//   ^^ meta.group -meta.path

    foo::<<T as Trait>::Assoc>();
//  ^^^ meta.path variable.function

    foo::<fn(i32) -> Result<u8, ()>>();
//  ^^^ meta.path variable.function

    foo::<for<'a> fn(&'a str) -> &'a str>();
//  ^^^ meta.path variable.function

    foo::<unsafe extern "C" fn(i32, ...) -> !>();
//  ^^^ meta.path variable.function

    foo::<Box<dyn Iterator<Item = u8> + Send + 'static>>();
//  ^^^ meta.path variable.function

    foo::<&'a mut [u8; 4]>();
//  ^^^ meta.path variable.function

    foo::<(i32, u32)>();
//  ^^^ meta.path variable.function

    foo::<()>();
//  ^^^ meta.path variable.function

    foo::<!>();
//  ^^^ meta.path variable.function

    foo::<'>'>();
//  ^^^ meta.path variable.function

    foo::<b'>'>();
//  ^^^ meta.path variable.function

    foo::<true>();
//  ^^^ meta.path variable.function

    foo::<-1>();
//  ^^^ meta.path variable.function

    foo::<{ 1 > 2 }>();
//  ^^^ meta.path variable.function

    foo::<{ 4 >> 1 }>();
//  ^^^ meta.path variable.function

    foo::<{ bar::<u8>() }>();
//  ^^^ meta.path variable.function
//          ^^^ meta.generic meta.block meta.path variable.function

    foo::<{ bar::<u8> }>();
//  ^^^ meta.path variable.function
//          ^^^ meta.generic meta.block meta.path variable.other -variable.function

r#match::<i32>();
// <- meta.path variable.function -keyword
//^^^^^ meta.path variable.function -keyword

x.r#type::<u8>();
//^^^^^^ meta.path variable.function -keyword

FOO_BAR::<i32>();
// <- meta.path variable.function -constant.other
//^^^^^ meta.path variable.function -constant.other

r#FOO::<i32>();
// <- meta.path variable.function -constant.other
//^^^ meta.path variable.function -constant.other

union::<i32>();
// <- meta.path variable.function -keyword
//^^^ meta.path variable.function -keyword

a.union::<i32>();
//^^^^^ meta.path variable.function -keyword

a.foo::<T>().bar::<U>()?.baz::<V>();
//^^^ variable.function
//           ^^^ variable.function
//                       ^^^ variable.function

"42".parse::<i32>();
//   ^^^^^ meta.path variable.function

tuple.0.parse::<i32>();
//      ^^^^^ meta.path variable.function

fut.await.parse::<i32>();
//  ^^^^^ keyword.control
//        ^^^^^ meta.path variable.function

// Non-call turbofish and boundary cases

let f = foo::<i32>;
//      ^^^ meta.path variable.other -variable.function

let f = std::mem::size_of::<u8>;
//                ^^^^^^^ meta.path variable.other -variable.function

let f = FOO_BAR::<i32>;
//      ^^^^^^^ meta.path constant.other -variable.function

let f = r#FOO::<i32>;
//      ^^^^^ meta.path constant.other -variable.function

let f = foo::<
//      ^^^ meta.path variable.other -variable.function
    u8,
>;

call(foo::<i32>);
// <- variable.function
//   ^^^ meta.path variable.other -variable.function

let arr = [foo::<i32>, bar::<u32>];
//         ^^^ meta.path variable.other -variable.function
//                     ^^^ meta.path variable.other -variable.function

let f = foo::<i32> as fn();
//      ^^^ meta.path variable.other -variable.function

let f = foo::<fn() -> i32>;
//      ^^^ meta.path variable.other -variable.function

let f = foo::<(i32, u32)>;
//      ^^^ meta.path variable.other -variable.function

let f = foo::<{ bar() }>;
//      ^^^ meta.path variable.other -variable.function
//              ^^^ variable.function

let f = foo::<{ bar::<u8>() }>;
//      ^^^ meta.path variable.other -variable.function
//              ^^^ meta.generic meta.block meta.path variable.function

let f = foo::<{ bar::<u8> }>;
//      ^^^ meta.path variable.other -variable.function
//              ^^^ meta.generic meta.block meta.path variable.other -variable.function
let g = after();
//      ^^^^^ variable.function

let a = pick::<{ let f = pick::<3>; 4 }>;
//      ^^^^ meta.path variable.other -variable.function
//                       ^^^^ meta.generic meta.block meta.path variable.other -variable.function

let f = foo::<i32>; bar();
//      ^^^ meta.path variable.other -variable.function
//                  ^^^ variable.function

my_type::<u8>::new();
// <- meta.path variable.other -variable.function
//^^^^^ meta.path variable.other -variable.function
//             ^^^ meta.path variable.function

my_type::<u8>::new::<i32>();
// <- meta.path variable.other -variable.function
//^^^^^ meta.path variable.other -variable.function
//             ^^^ meta.path variable.function

Vec::<u8>::with_capacity(10);
// <- meta.path support.type -variable.function
//^ meta.path support.type -variable.function
//         ^^^^^^^^^^^^^ meta.path variable.function

Some::<i32>(5);
// <- meta.path support.type -variable.function
//^^ meta.path support.type -variable.function

BasicStruct::<i32>(5);
// <- meta.path storage.type -variable.function
//^^^^^^^^^ meta.path storage.type -variable.function

my_struct::<u8> { x: 1 };
// <- meta.path variable.other -variable.function
//^^^^^^^ meta.path variable.other -variable.function

    foo::<i32>.bar();
//  ^^^ meta.path variable.other -variable.function
//             ^^^ variable.function

let f = foo::<i32> // line comment
//      ^^^ meta.path variable.other -variable.function
;

    foo:: /* comment */ bar();
//  ^^^ meta.path variable.other -variable.function
//        ^^^^^^^^^^^^^ comment.block
//                      ^^^ meta.path variable.function

let f = foo:: /* comment */
//      ^^^ meta.path variable.other -variable.function
    bar();
//  ^^^ meta.path variable.function

let x = foo < bar > (z);
//      ^^^ variable.other -variable.function
//          ^ keyword.operator.comparison
//                ^ keyword.operator.comparison

    foo::<Vec<i32>();
//  ^^^ meta.path variable.other -variable.function

    foo::<Vec<i32>; bar();
//  ^^^ meta.path variable.other -variable.function
//                  ^^^ variable.function

    foo::<();
//  ^^^ meta.path variable.other -variable.function

    foo::< ; ();
//  ^^^ meta.path variable.other -variable.function
