PREFIX ?= /usr/local
LIBDIR ?= $(PREFIX)/lib
CONFDIR ?= /etc

UNAME_S := $(shell uname -s)
ifeq ($(UNAME_S),Darwin)
  LIB_EXT := dylib
  INJECT_VAR := DYLD_INSERT_LIBRARIES
else
  LIB_EXT := so
  INJECT_VAR := LD_PRELOAD
endif

LIB_NAME := libsaferm.$(LIB_EXT)
CONF_NAME := saferm.toml

.PHONY: build install uninstall info clean

build:
	cargo build --release

install: build
	install -d $(DESTDIR)$(LIBDIR)
	install -m 755 target/release/$(LIB_NAME) $(DESTDIR)$(LIBDIR)/$(LIB_NAME)
	@if [ ! -f $(DESTDIR)$(CONFDIR)/$(CONF_NAME) ]; then \
		install -d $(DESTDIR)$(CONFDIR); \
		install -m 644 examples/example.toml $(DESTDIR)$(CONFDIR)/$(CONF_NAME); \
		echo "Installed default config to $(CONFDIR)/$(CONF_NAME)"; \
	else \
		echo "Config $(CONFDIR)/$(CONF_NAME) already exists, skipping"; \
	fi
	@echo ""
	@echo "=== Installed ==="
	@echo "  Library: $(LIBDIR)/$(LIB_NAME)"
	@echo "  Config:  $(CONFDIR)/$(CONF_NAME)"
	@echo ""
	@echo "To activate, add to your shell profile (~/.bashrc, ~/.zshrc, etc.):"
	@echo ""
	@echo "  export $(INJECT_VAR)=$(LIBDIR)/$(LIB_NAME)"
	@echo ""

uninstall:
	rm -f $(DESTDIR)$(LIBDIR)/$(LIB_NAME)
	@echo "Removed $(LIBDIR)/$(LIB_NAME)"
	@echo "Config $(CONFDIR)/$(CONF_NAME) was NOT removed (manual cleanup if desired)"

info:
	@echo "Library:    $(LIBDIR)/$(LIB_NAME)"
	@echo "Config:     $(CONFDIR)/$(CONF_NAME)"
	@echo "Activate:   export $(INJECT_VAR)=$(LIBDIR)/$(LIB_NAME)"

clean:
	cargo clean
