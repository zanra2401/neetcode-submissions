class MinStack:
    def __init__(self):
        self.stack: list[int] = []
        self.min_stack: list[int] = []

    def push(self, val: int) -> None:
        isize: int = len(self.min_stack)
        if isize == 0:
            self.min_stack.append(val)

        for eli in range(isize):
            if self.min_stack[eli] < val:
                self.min_stack.insert(eli, val)
                break

            if eli == isize - 1:
                self.min_stack.append(val)
                break

        self.stack.append(val)

    def pop(self) -> None:
        val: int = self.stack.pop()
        isize: int = len(self.min_stack)
        for eli in range(isize):
            if self.min_stack[eli] == val:
                self.min_stack.pop(eli)
                break

    def top(self) -> int:
        return self.stack[-1]

    def getMin(self) -> int:
        return self.min_stack[-1]