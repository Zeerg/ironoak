package taskboard

import (
	"net/http"

	"github.com/gin-gonic/gin"
)

func registerRoutes(app *gin.Engine, h *handlers) {
	app.GET("/health", func(c *gin.Context) {
		c.JSON(http.StatusOK, gin.H{"status": "ok"})
	})
	tasks := app.Group("/api/tasks")
	tasks.GET("", handle(h.list))
	tasks.POST("", handle(h.create))
	tasks.GET("/:id", handle(h.get))
	tasks.PUT("/:id", handle(h.replace))
	tasks.DELETE("/:id", handle(h.delete))
	app.NoRoute(func(c *gin.Context) {
		writeError(c, &appError{status: http.StatusNotFound, Code: "route_not_found", Message: "route not found"})
	})
	app.NoMethod(func(c *gin.Context) {
		writeError(c, &appError{status: http.StatusMethodNotAllowed, Code: "method_not_allowed", Message: "method not allowed"})
	})
}
