
match command.split():
    case ["drop", *objects]:
        for obj in objects:
            character.drop(obj, current_room)

