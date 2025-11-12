#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>

#define NUM_THREADS 4
#define COUNT_LIMIT 100000

int counter = 0;
pthread_mutex_t counter_mutex1;
pthread_mutex_t counter_mutex2;

void *increment_counter(void *arg) {
  int use_mutex = *(int *)arg;
  if (use_mutex) {
    for (int i = 0; i < COUNT_LIMIT; i++) {
      pthread_mutex_lock(&counter_mutex1);
      ++counter;
      ++counter;
      ++counter;
      ++counter;
      pthread_mutex_unlock(&counter_mutex1);
    }
  } else {
    for (int i = 0; i < COUNT_LIMIT; i++) {
      counter++;
    }
  }
  printf("Thread done. Current counter value: %d\n", counter);
  return NULL;
}

int main(int argc, char *argv[]) {
  int use_mutex = argc > 1;

  pthread_t threads[NUM_THREADS];
  pthread_mutex_init(&counter_mutex1, NULL);

  // Create threads
  for (int i = 0; i < NUM_THREADS; i++) {
    if (pthread_create(&threads[i], NULL, increment_counter, &use_mutex) != 0) {
      exit(EXIT_FAILURE);
    }
  }

  // Join threads
  for (int i = 0; i < NUM_THREADS; i++) {
    // if (pthread_join(threads[i], NULL) != 0) {
    //   exit(EXIT_FAILURE);
    // }
  }

  // pthread_mutex_destroy(&counter_mutex1);

  printf("Final counter value: %d\n", counter);
  printf("use_mutex: %d\n", use_mutex);
  return 0;
}
