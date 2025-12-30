TODOS:

24.12.2025
1. Fix multiline input and editing - DONE
2. Refactor the code into separate files - DONE
3. Make the input and notepad key events functionality common - DONE
4. Push input to the logs and refactor the thread to respond to the input (while logs keeps running) -> Moved event loop to main and using event channel - DONE
- Replace with a curl method to check if the shell code is decoupled (configurablity)
5. Add a command to clear the logs - DONE

25.12.2025
1. Look into Stateful widget instead of using traits for reusibility? and removing .clone(s) -> Removed delegating state handling and mutation based on layouts, single App with multi render functions - DONE
2. Add scrollbar functionality
3. Fix multiline deleting edge case
4. Stream input to output pane, and replaceable thread function without any changes to the core -> Move into a runtme object for cleaner code - DONE

26.12.2025
1. Refactor layouts to support easily adding new layouts - DONE
2. Add multiple panes support with local session management - DONE
3. Build small fake responder instead of default output buffering and make it session isolated

28.12.2025
1. Session based CRUD functionality (using filesystem?)
2. Implement popup for renaming the tab and for navigating mutiple results
3. Add internal event catching mechanism for keys and supporting adhoc panels like Popups, etc.

29.12.2025
1. 
