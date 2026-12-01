from collections import Counter
import math

def part1():
    f = open("puzzle.txt", "r")
    counts =  Counter(f)
    ids = [int(elem[:-1]) for elem, _ in sorted(counts.most_common(),key=lambda x:(-x[1], x[0]))[:3]]
    print(math.prod(ids))

def part2():
    f = open("puzzle.txt", "r")
    counts =  Counter(map(lambda x: int(x.replace('\n', '')), f))
    ids = [elem for elem, _ in sorted(counts.most_common(),key=lambda x:(-x[1], x[0]))[-3:]]
    print(math.prod(ids))

part1()
part2()
