package taskboard

import "github.com/gin-gonic/gin"

// New returns an HTTP application with a new, empty task repository.
func New() *gin.Engine {
	app := gin.New()
	app.HandleMethodNotAllowed = true
	app.RedirectTrailingSlash = false
	app.RedirectFixedPath = false
	app.Use(responseHeaders(), recoverPanics())
	registerRoutes(app, &handlers{service: newService(newRepository())})
	return app
}
