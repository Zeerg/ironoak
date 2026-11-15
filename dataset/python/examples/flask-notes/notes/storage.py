"""Store immutable notes and check revisions while the store is locked."""

from collections import Counter
from collections.abc import Callable
from dataclasses import dataclass, replace
from datetime import UTC, datetime
from threading import RLock

from .errors import APIError


def utc_now() -> datetime:
    return datetime.now(UTC)


@dataclass(frozen=True, slots=True)
class Note:
    id: int
    title: str
    body: str
    tags: tuple[str, ...]
    archived: bool
    revision: int
    created_at: datetime
    updated_at: datetime

    def to_dict(self) -> dict[str, object]:
        return {
            "id": self.id,
            "title": self.title,
            "body": self.body,
            "tags": list(self.tags),
            "archived": self.archived,
            "revision": self.revision,
            "created_at": self.created_at.isoformat(),
            "updated_at": self.updated_at.isoformat(),
        }


class NoteStore:
    def __init__(self, clock: Callable[[], datetime] = utc_now):
        self._clock = clock
        self._lock = RLock()
        self._notes: dict[int, Note] = {}
        self._next_id = 1

    def count(self) -> int:
        with self._lock:
            return len(self._notes)

    def _get(self, note_id: int) -> Note:
        note = self._notes.get(note_id)
        if note is None:
            raise APIError(404, "note_not_found", "The note does not exist.")
        return note

    def _check_revision(self, note: Note, expected: int) -> None:
        if note.revision != expected:
            raise APIError(
                409,
                "revision_conflict",
                "The note changed. Read it again before writing.",
                details={"current_revision": note.revision},
            )

    def create(self, *, title: str, body: str, tags: tuple[str, ...], archived: bool) -> Note:
        with self._lock:
            now = self._clock()
            note = Note(self._next_id, title, body, tags, archived, 1, now, now)
            self._notes[note.id] = note
            self._next_id += 1
            return note

    def get(self, note_id: int) -> Note:
        with self._lock:
            return self._get(note_id)

    def list_notes(
        self, *, q: str, tag: str | None, archived: bool | None, offset: int, limit: int
    ) -> tuple[list[Note], int]:
        with self._lock:
            needle = q.casefold()
            matches = [
                note
                for note in sorted(self._notes.values(), key=lambda item: item.id)
                if (archived is None or note.archived == archived)
                and (tag is None or tag in note.tags)
                and needle in f"{note.title} {note.body}".casefold()
            ]
            return matches[offset : offset + limit], len(matches)

    def update(self, note_id: int, *, revision: int, changes: dict) -> Note:
        with self._lock:
            note = self._get(note_id)
            self._check_revision(note, revision)
            updated = replace(note, **changes, revision=note.revision + 1, updated_at=self._clock())
            self._notes[note_id] = updated
            return updated

    def delete(self, note_id: int, *, revision: int) -> None:
        with self._lock:
            note = self._get(note_id)
            self._check_revision(note, revision)
            del self._notes[note_id]

    def tag_counts(self, *, archived: bool | None) -> list[dict[str, object]]:
        with self._lock:
            counts = Counter(
                tag
                for note in self._notes.values()
                if archived is None or note.archived == archived
                for tag in note.tags
            )
            return [{"name": tag, "count": counts[tag]} for tag in sorted(counts)]
