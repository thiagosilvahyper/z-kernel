# Z-Kernel 3.0 Makefile
# Raspberry Pi 4 (BCM2711) AArch64

# Configuration
TARGET = aarch64-unknown-none
KERNEL = z-kernel
KERNEL_ELF = target/$(TARGET)/release/$(KERNEL)
KERNEL_BIN = kernel8.img

# Rust toolchain
CARGO = cargo
RUSTFLAGS = -C link-arg=-Tlinker.ld

# Tools
OBJCOPY = cargo objcopy --
OBJDUMP = cargo objdump --
SIZE = rust-size

# QEMU for testing
QEMU = qemu-system-aarch64
QEMU_MACHINE = raspi4b
QEMU_FLAGS = -M $(QEMU_MACHINE) -serial stdio -nographic

# Colors for output
COLOR_RESET = \033[0m
COLOR_BOLD = \033[1m
COLOR_GREEN = \033[32m
COLOR_YELLOW = \033[33m
COLOR_BLUE = \033[34m

.PHONY: all build clean test qemu deploy size check clippy doc help

# Default target
all: build

# Help
help:
	@echo "$(COLOR_BOLD)Z-Kernel 3.0 Build System$(COLOR_RESET)"
	@echo ""
	@echo "$(COLOR_GREEN)Available targets:$(COLOR_RESET)"
	@echo "  $(COLOR_BOLD)build$(COLOR_RESET)      - Build kernel (release mode)"
	@echo "  $(COLOR_BOLD)debug$(COLOR_RESET)      - Build kernel (debug mode)"
	@echo "  $(COLOR_BOLD)clean$(COLOR_RESET)      - Clean build artifacts"
	@echo "  $(COLOR_BOLD)test$(COLOR_RESET)       - Run tests"
	@echo "  $(COLOR_BOLD)qemu$(COLOR_RESET)       - Run in QEMU"
	@echo "  $(COLOR_BOLD)qemu-gdb$(COLOR_RESET)   - Run in QEMU with GDB server"
	@echo "  $(COLOR_BOLD)deploy$(COLOR_RESET)     - Deploy to SD card"
	@echo "  $(COLOR_BOLD)size$(COLOR_RESET)       - Show binary size"
	@echo "  $(COLOR_BOLD)check$(COLOR_RESET)      - Run cargo check"
	@echo "  $(COLOR_BOLD)clippy$(COLOR_RESET)     - Run clippy linter"
	@echo "  $(COLOR_BOLD)doc$(COLOR_RESET)        - Generate documentation"
	@echo "  $(COLOR_BOLD)help$(COLOR_RESET)       - Show this help"
	@echo ""
	@echo "$(COLOR_YELLOW)Example usage:$(COLOR_RESET)"
	@echo "  make build    # Build kernel"
	@echo "  make qemu     # Test in QEMU"
	@echo "  make deploy   # Deploy to Raspberry Pi"

# Build kernel (release)
build:
	@echo "$(COLOR_BOLD)$(COLOR_GREEN)Building Z-Kernel 3.0 (release)...$(COLOR_RESET)"
	@RUSTFLAGS="$(RUSTFLAGS)" $(CARGO) build --release --target $(TARGET)
	@echo "$(COLOR_GREEN)Converting to binary...$(COLOR_RESET)"
	@$(OBJCOPY) --release -- -O binary $(KERNEL_BIN)
	@echo "$(COLOR_BOLD)$(COLOR_GREEN)Build complete: $(KERNEL_BIN)$(COLOR_RESET)"
	@$(MAKE) size

# Build kernel (debug)
debug:
	@echo "$(COLOR_BOLD)$(COLOR_YELLOW)Building Z-Kernel 3.0 (debug)...$(COLOR_RESET)"
	@RUSTFLAGS="$(RUSTFLAGS)" $(CARGO) build --target $(TARGET)
	@$(OBJCOPY) -- -O binary $(KERNEL_BIN)
	@echo "$(COLOR_BOLD)$(COLOR_YELLOW)Debug build complete: $(KERNEL_BIN)$(COLOR_RESET)"

# Clean build artifacts
clean:
	@echo "$(COLOR_YELLOW)Cleaning build artifacts...$(COLOR_RESET)"
	@$(CARGO) clean
	@rm -f $(KERNEL_BIN)
	@echo "$(COLOR_GREEN)Clean complete$(COLOR_RESET)"

# Run tests
test:
	@echo "$(COLOR_BLUE)Running tests...$(COLOR_RESET)"
	@$(CARGO) test --target x86_64-unknown-linux-gnu

# Run in QEMU
qemu: build
	@echo "$(COLOR_BOLD)$(COLOR_BLUE)Running in QEMU...$(COLOR_RESET)"
	@echo "$(COLOR_YELLOW)Press Ctrl+A then X to exit$(COLOR_RESET)"
	@$(QEMU) $(QEMU_FLAGS) -kernel $(KERNEL_BIN)

# Run in QEMU with GDB server
qemu-gdb: build
	@echo "$(COLOR_BOLD)$(COLOR_BLUE)Running in QEMU with GDB server...$(COLOR_RESET)"
	@echo "$(COLOR_YELLOW)Connect with: gdb-multiarch -ex 'target remote :1234' $(KERNEL_ELF)$(COLOR_RESET)"
	@$(QEMU) $(QEMU_FLAGS) -kernel $(KERNEL_BIN) -s -S

# Deploy to SD card (requires MOUNT_POINT environment variable)
deploy: build
	@if [ -z "$(MOUNT_POINT)" ]; then \
		echo "$(COLOR_YELLOW)Error: MOUNT_POINT not set$(COLOR_RESET)"; \
		echo "Usage: make deploy MOUNT_POINT=/path/to/sdcard/boot"; \
		exit 1; \
	fi
	@echo "$(COLOR_BOLD)$(COLOR_GREEN)Deploying to $(MOUNT_POINT)...$(COLOR_RESET)"
	@cp $(KERNEL_BIN) $(MOUNT_POINT)/
	@sync
	@echo "$(COLOR_GREEN)Deployment complete$(COLOR_RESET)"

# Show binary size
size:
	@echo "$(COLOR_BLUE)Binary size:$(COLOR_RESET)"
	@ls -lh $(KERNEL_BIN) | awk '{print "  " $$5 "  " $$9}'
	@echo ""
	@echo "$(COLOR_BLUE)Section sizes:$(COLOR_RESET)"
	@$(SIZE) $(KERNEL_ELF) 2>/dev/null || echo "  (rust-size not available)"

# Check code
check:
	@echo "$(COLOR_BLUE)Running cargo check...$(COLOR_RESET)"
	@$(CARGO) check --target $(TARGET)

# Run clippy
clippy:
	@echo "$(COLOR_BLUE)Running clippy...$(COLOR_RESET)"
	@$(CARGO) clippy --target $(TARGET)

# Generate documentation
doc:
	@echo "$(COLOR_BLUE)Generating documentation...$(COLOR_RESET)"
	@$(CARGO) doc --target $(TARGET) --open

# Dump assembly
asm: build
	@echo "$(COLOR_BLUE)Dumping assembly...$(COLOR_RESET)"
	@$(OBJDUMP) --release -- -d > $(KERNEL).asm
	@echo "$(COLOR_GREEN)Assembly dumped to $(KERNEL).asm$(COLOR_RESET)"

# Show kernel info
info:
	@echo "$(COLOR_BOLD)Z-Kernel 3.0 Information$(COLOR_RESET)"
	@echo ""
	@echo "$(COLOR_GREEN)Target:$(COLOR_RESET)     $(TARGET)"
	@echo "$(COLOR_GREEN)Kernel:$(COLOR_RESET)     $(KERNEL_BIN)"
	@echo "$(COLOR_GREEN)Hardware:$(COLOR_RESET)   Raspberry Pi 4 (BCM2711)"
	@echo "$(COLOR_GREEN)Features:$(COLOR_RESET)   AI-Native Scheduler, Multikernel, Exokernel"
	@echo ""
