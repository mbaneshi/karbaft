# 0010 — Runtime-defined fields · one-way (not built yet)

**Decision.** Types defined by modules get real tables. Fields a user adds at runtime go into a JSON column on that table; frequently queried ones get a generated column and an index. No EAV.
**Why.** Real tables keep queries, permissions and export simple; JSON keeps user customization cheap; EAV turns every query into a join maze.
