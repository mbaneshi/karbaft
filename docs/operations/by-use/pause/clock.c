/* The wall clock of one program, moved by the milliseconds that stand in the file CLOCK_BY. The monotonic clock is left alone.
   cc -shared -fPIC -O2 -o clock.so clock.c -ldl */
#define _GNU_SOURCE
#include <dlfcn.h>
#include <fcntl.h>
#include <stdlib.h>
#include <sys/time.h>
#include <time.h>
#include <unistd.h>
static long long by(void) {
    static __thread int fd = -2; char b[32] = {0};
    if (fd == -2) { const char *p = getenv("CLOCK_BY"); fd = p ? open(p, O_RDONLY | O_CLOEXEC) : -1; }
    return fd < 0 || pread(fd, b, 31, 0) <= 0 ? 0 : atoll(b);
}
static void move(struct timespec *t) {
    long long n = t->tv_sec * 1000000000LL + t->tv_nsec + by() * 1000000LL;
    t->tv_sec = n / 1000000000LL; t->tv_nsec = n % 1000000000LL;
}
int clock_gettime(clockid_t c, struct timespec *t) {
    static int (*real)(clockid_t, struct timespec *);
    if (!real) real = dlsym(RTLD_NEXT, "clock_gettime");
    int r = real(c, t);
    if (!r && (c == CLOCK_REALTIME || c == CLOCK_REALTIME_COARSE)) move(t);
    return r;
}
int gettimeofday(struct timeval *restrict v, void *restrict z) {
    struct timespec t; int r = clock_gettime(CLOCK_REALTIME, &t);
    v->tv_sec = t.tv_sec; v->tv_usec = t.tv_nsec / 1000; return r;
}
time_t time(time_t *o) { struct timespec t; clock_gettime(CLOCK_REALTIME, &t); if (o) *o = t.tv_sec; return t.tv_sec; }
