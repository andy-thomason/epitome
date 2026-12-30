// clause: 6.7.1
// expect: error
// gcc: yes
// 6.7.1: at most one storage-class specifier in a declaration (apart from
// thread_local with static or extern, and constexpr/auto/register/static).
static extern int x;
int main(void) { return x; }
