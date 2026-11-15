package taskboard

import (
	"net/http"

	"github.com/gin-gonic/gin"
)

func responseHeaders() gin.HandlerFunc {
	return func(c *gin.Context) {
		c.Header("X-App-Name", "gin-taskboard")
		c.Next()
	}
}

func recoverPanics() gin.HandlerFunc {
	return func(c *gin.Context) {
		defer func() {
			if recovered := recover(); recovered != nil {
				writeError(c, &appError{status: http.StatusInternalServerError, Code: "internal_error", Message: "internal server error"})
			}
		}()
		c.Next()
	}
}
