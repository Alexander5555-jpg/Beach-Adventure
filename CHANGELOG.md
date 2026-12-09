# Changelog

All notable changes to Beach-Adventure are documented here.



## [0.2.2] - 2026-12-09
-The game asks the player to input their name


	
## [0.2.1] - 2026-12-07
- The name of the game has been changed from Beach Adventure to Island Game


	
## [0.2.0] - 2026-12-05

### Changed
- Began rewriting the project in Rust.
- Moved the original Python implementation to the `legacy` branch.

## [0.1.3] - 2026-11-08

### Added
- New ending triggered when the player uses the lighter
  on the forest.

### Changed
- The program now exits after an ending.

## [0.1.2] - 2026-10-23

### Added
- Inventory list, accessible through option 4
  ("Examine the items in your pockets").
- Separate functions for each location
  (ocean, beach, forest).

### Changed
- Rewrote the game from scratch.
- Stored the story introduction in a list and introduced
  a `say()` helper.
- The menu now returns after each choice instead of
  ending the game.

## [0.1.1] - 2026-09-26

### Fixed
- Selecting an unavailable option now repeats the question
  instead of terminating the program.

## [0.1.0] - 2026-09-20

### Added
- Initial game start, including player name input
  and the first choice.

Initial release.
