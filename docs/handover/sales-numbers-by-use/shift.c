// Moves the wall clock of one process to SHIFT_TO (unix seconds) at its start; the monotonic clock stays.
#define _GNU_SOURCE
#include <time.h>
#include <stdlib.h>
#include <unistd.h>
#include <sys/syscall.h>
#include <sys/time.h>
static long off; static int set;
static void init(void){ if(!set){ struct timespec t; syscall(SYS_clock_gettime, CLOCK_REALTIME, &t); const char*e=getenv("SHIFT_TO"); off = e? atol(e)-t.tv_sec : 0; set=1; } }
int clock_gettime(clockid_t c, struct timespec*t){ int r=syscall(SYS_clock_gettime,c,t); if(!r && (c==CLOCK_REALTIME||c==CLOCK_REALTIME_COARSE)){ init(); t->tv_sec+=off; } return r; }
int gettimeofday(struct timeval*tv, void*z){ struct timespec t; clock_gettime(CLOCK_REALTIME,&t); if(tv){tv->tv_sec=t.tv_sec; tv->tv_usec=t.tv_nsec/1000;} return 0; }
time_t time(time_t*p){ struct timespec t; clock_gettime(CLOCK_REALTIME,&t); if(p)*p=t.tv_sec; return t.tv_sec; }
