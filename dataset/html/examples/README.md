# HTML Examples

These nine complete pages work offline with one local stylesheet.
They use no scripts, remote fonts, remote images, or external resources.
Open `index.html` in a browser to visit each scenario.

| Pages | Scenario |
| --- | --- |
| `taskboard/board.html`, `task-detail.html`, `new-task.html` | The Harbor release board, task 101, and an accessible task form |
| `bookstore/catalog.html`, `order.html` | Harbor Books stock and the $88.00 sample order 201 |
| `admin/settings.html` | Service settings, roles, and an audit table |
| `docs/api-guide.html`, `accessibility.html` | API examples and a manual review guide |
| `index.html` | The local scenario index |

The board matches the JSON and SQL seed snapshot before task 101 completes.
Book titles, prices, and stock match the TOML catalog and SQL bookstore seed.
Forms demonstrate native controls. They open local sample pages and do not save data.
No form requests credentials or payment details.
The card template is inert. It does not require a script to display the page.
The SVG chart has a text description and a visible legend.

Run this structural check from the repository root:

```sh
python3 -m unittest discover -s dataset/html/examples -p 'test_*.py' -v
```

For optional local browsing, run:

```sh
python3 -m http.server 8008 --bind 127.0.0.1 --directory dataset/html/examples
```

Then open `http://127.0.0.1:8008/`. Stop the server with Ctrl+C.
The test uses Python `html.parser`, `pathlib`, `urllib.parse`, and `unittest` only.
It checks explicit tag nesting, page landmarks, labels, table captions, local links, and resource restrictions.
It is not an HTML5 conformance checker or a browser accessibility test.
The manual guide lists checks that still need a browser and human review.
No command or browser check was run when these examples were authored.
