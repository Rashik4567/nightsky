import engine
from time import perf_counter_ns

def main():
    engine.run()

if __name__ == '__main__':
    start = perf_counter_ns()
    main()
    finish = perf_counter_ns()
    print(f'Time took to execute: {finish - start}')