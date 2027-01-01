// Runs each function on a stack too small for it, over a guard page and
// then memory that is not the stack's, and says whether it stopped at the
// guard; and on a stack large enough.
#define _GNU_SOURCE
#include <pthread.h>
#include <signal.h>
#include <stdio.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/wait.h>
#include <unistd.h>

void three_pages(void), many_pages(long), aligned(void), dynamic(long), small(void);
void use(char *p) { p[1] = p[0]; }

static void *f0(void *x) { return three_pages(), x; }
static void *f1(void *x) { return many_pages(1), x; }
static void *f2(void *x) { return aligned(), x; }
static void *f3(void *x) { return dynamic(100000), x; }
static void *f4(void *x) { return dynamic(10), small(), x; }

enum { BELOW = 1 << 20, GUARD = 4096, STACK = 1 << 20 };

static void run(const char *name, void *(*f)(void *), int pages) {
    char *m = mmap(0, BELOW + GUARD + STACK, PROT_READ | PROT_WRITE, MAP_SHARED | MAP_ANONYMOUS, -1, 0);
    mprotect(m + BELOW, GUARD, PROT_NONE);
    fflush(stdout);
    pid_t p = fork();
    if (!p) {
        // The thread is left with `pages` pages of its stack, or all.
        pthread_attr_t a;
        pthread_attr_init(&a);
        pthread_attr_setstack(&a, m + BELOW + GUARD, STACK);
        if (pages) mprotect(m + BELOW + GUARD, STACK - pages * 4096, PROT_READ | PROT_WRITE);
        if (pages) mprotect(m + BELOW + GUARD + STACK - (pages + 1) * 4096, 4096, PROT_NONE);
        pthread_t t;
        if (pthread_create(&t, &a, f, 0)) _exit(2);
        pthread_join(t, 0);
        _exit(0);
    }
    int st;
    waitpid(p, &st, 0);
    int dirty = 0;
    for (int i = 0; i < BELOW + GUARD + STACK - (pages + 1) * 4096; i += i == BELOW - 1 ? GUARD + 1 : 1) dirty |= m[i];
    printf("%s, %s: %s%s\n", name, pages ? "little stack" : "enough stack",
           WIFSIGNALED(st) ? "stopped by a signal" : "returned", pages && dirty ? ", and wrote past the guard" : "");
    munmap(m, BELOW + GUARD + STACK);
}

int main(void) {
    struct {
        const char *name;
        void *(*f)(void *);
    } fs[] = {{"three pages", f0}, {"many pages", f1}, {"aligned", f2}, {"dynamic", f3}, {"small", f4}};
    for (unsigned i = 0; i < sizeof fs / sizeof *fs; i++) {
        run(fs[i].name, fs[i].f, 0);
        run(fs[i].name, fs[i].f, 2);
    }
}
