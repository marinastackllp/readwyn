# The north star

Each commit moves the repository toward these five rules, or keeps it as near to them as it was.

1. **`main` always works.** A machine checks each change before it reaches `main`.
2. **A feature lives in one place.** An agent can change a feature without the code of the other features.
3. **Each crate has one job.** The dependencies between the crates point in one direction.
4. **Each fact has one home.** The documents describe the app of today. Git holds the history.
5. **The tests prove that the app works for a user.** They use the app that ships, on the systems that it ships for, from the first click to the saved data. They run without a request, and they find a fault before a person does.
