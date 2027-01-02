// SYNTAX TEST "Packages/C++/C++.sublime-syntax"

namespace N {

class X
{
  public:
    int a;
    int b;
};

class Y : public X
{
  public:
    int c;
}

} // namespace N

int main()
{
    N::
//   ^^ punctuation.accessor
}

int main()
{
    N::X x;
    x.
//   ^ punctuation.accessor
}

int main()
{
    N::X x;
    x..
//   ^^ - punctuation.accessor
}

int main()
{
    N::X x;
    x...
//   ^^^ keyword - punctuation.accessor
}

int main()
{
    N::X* x = new X();
    x->
//   ^^ punctuation.accessor
}

int main()
{
    N::Y y;
    y.X::
//   ^ punctuation.accessor
//     ^^ punctuation.accessor
}

int main()
{
    N::Y* y = new Y();
    y->X::
//   ^^ punctuation.accessor
//      ^^ punctuation.accessor
}

int main()
{
    x.*ptr;
//   ^^ punctuation.accessor.pointer-to-member.c++
    p->*ptr;
//   ^^^ punctuation.accessor.pointer-to-member.c++
    padstat.*(e->second.pad_axis);
//         ^^ punctuation.accessor.pointer-to-member.c++
//           ^ punctuation.section.group.begin
//             ^^ punctuation.accessor.arrow
//                     ^ punctuation.accessor.dot
//                              ^ punctuation.section.group.end - invalid
    p->*(ptr);
//   ^^^ punctuation.accessor.pointer-to-member.c++
//          ^ punctuation.section.group.end - invalid
    p->*((ptr));
//   ^^^ punctuation.accessor.pointer-to-member.c++
//      ^^ punctuation.section.group.begin
//           ^^ punctuation.section.group.end - invalid
    x.operator->*(ptr);
//    ^^^^^^^^^^^ variable.function.member
    f(args...);
//        ^^^ keyword.operator.variadic - punctuation.accessor
}
