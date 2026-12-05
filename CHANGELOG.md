# Changelog

All notable changes to this project will be documented in this file.

## [Unreleased] / Planned
- Add more endings



	
## [0.2.0] - 2026-12-05
- Began rewriting the project in Rust

	
	
## [0.1.3] - 2026-11-08
	
### Added
- New ending triggered when the player uses the lighter on the forest.

### Changed
- The program now exits after the ending,


	
## [0.1.2] - 2026-10-23

### Added
- Inventory list, viewable with option 4 ("Examine the items in your pockets")
- Separate function for each location (ocean, beach, forest)

### Changed
- The game was rewritten from scratch
- Story intro is now stored in a list and printed with a `say()` helper
- The menu now returns after each choice instead of ending the game

## [0.1.1] - 2026-09-26

### Fixed
- When a player picks an unavailable option, the question now repeats instead of ending the program

## [0.1.0] - 2026-09-20

### Added
- Game start: asks the player for their name and their first choice

_First release._
