def convert(number: int):
    return "".join(
        [
            sound
            for num, sound in {3: "Pling", 5: "Plang", 7: "Plong"}.items()
            if number % num == 0
        ]
    ) or str(number)
