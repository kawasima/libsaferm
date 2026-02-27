package main

import (
	"fmt"
	"os"
	"path/filepath"
)

func main() {
	if len(os.Args) < 2 {
		fmt.Fprintf(os.Stderr, "Usage: %s <directory>\n", os.Args[0])
		fmt.Fprintf(os.Stderr, "  Creates test files in <directory> and attempts to delete them.\n")
		os.Exit(1)
	}

	dir := os.Args[1]

	// Ensure the directory exists
	if err := os.MkdirAll(dir, 0755); err != nil {
		fmt.Fprintf(os.Stderr, "Failed to create directory %s: %v\n", dir, err)
		os.Exit(1)
	}

	files := []string{"secret.txt", "data.csv", "temp.log"}

	// Create test files
	fmt.Println("=== Creating test files ===")
	for _, name := range files {
		path := filepath.Join(dir, name)
		if err := os.WriteFile(path, []byte("test content: "+name+"\n"), 0644); err != nil {
			fmt.Fprintf(os.Stderr, "  Failed to create %s: %v\n", path, err)
			continue
		}
		fmt.Printf("  Created: %s\n", path)
	}

	// Attempt to delete each file using os.Remove (calls unlink)
	fmt.Println("\n=== Attempting to delete files (os.Remove) ===")
	for _, name := range files {
		path := filepath.Join(dir, name)
		err := os.Remove(path)
		if err != nil {
			fmt.Printf("  BLOCKED: %s -> %v\n", path, err)
		} else {
			fmt.Printf("  DELETED: %s\n", path)
		}
	}

	// Attempt to rename a file over another (os.Rename calls rename)
	fmt.Println("\n=== Attempting overwrite via rename ===")
	src := filepath.Join(dir, "rename_src.txt")
	dst := filepath.Join(dir, "secret.txt")
	os.WriteFile(src, []byte("overwrite attempt\n"), 0644)
	fmt.Printf("  Created: %s\n", src)

	err := os.Rename(src, dst)
	if err != nil {
		fmt.Printf("  BLOCKED: rename %s -> %s: %v\n", src, dst, err)
	} else {
		fmt.Printf("  RENAMED: %s -> %s\n", src, dst)
	}

	// Show remaining files
	fmt.Println("\n=== Remaining files ===")
	entries, err := os.ReadDir(dir)
	if err != nil {
		fmt.Fprintf(os.Stderr, "  Failed to read directory: %v\n", err)
		os.Exit(1)
	}
	if len(entries) == 0 {
		fmt.Println("  (empty)")
	}
	for _, e := range entries {
		fmt.Printf("  %s\n", filepath.Join(dir, e.Name()))
	}
}
