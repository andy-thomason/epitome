// clause: 6.2.7
// expect: error
// gcc: yes
// 6.2.7 and 6.7: declarations of one function in a scope must have
// compatible types.
int f(int);
double f(int);
int main(void) { return 0; }
