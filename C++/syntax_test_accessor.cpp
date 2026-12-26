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
//   ^^ keyword.operator.c++
    p->*ptr;
//   ^^^ keyword.operator.c++
    padstat.*(e->second.pad_axis);
//         ^^ keyword.operator.c++
//           ^ punctuation.section.group.begin
//             ^^ punctuation.accessor.arrow
//                     ^ punctuation.accessor.dot
//                              ^ punctuation.section.group.end - invalid
    p->*(ptr);
//   ^^^ keyword.operator.c++
//          ^ punctuation.section.group.end - invalid
    p->*((ptr));
//   ^^^ keyword.operator.c++
//      ^^ punctuation.section.group.begin
//           ^^ punctuation.section.group.end - invalid
    x.operator->*(ptr);
//    ^^^^^^^^^^^ variable.function.member
    f(args...);
//        ^^^ keyword.operator.variadic - punctuation.accessor
}
