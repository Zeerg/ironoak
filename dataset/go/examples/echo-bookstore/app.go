package bookstore

import "github.com/labstack/echo/v4"

// New returns an HTTP application with a new, empty book repository.
func New() *echo.Echo {
	app := echo.New()
	app.HideBanner = true
	app.HidePort = true
	app.HTTPErrorHandler = errorHandler
	app.Use(responseHeaders, recoverPanics)
	registerRoutes(app, &handlers{service: newService(newRepository())})
	return app
}
