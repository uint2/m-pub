Feature: Git Numbering

  All the scenarios related to git-nu.

  Scenario: Staging files using numbers
    Given a repo is init'd at [.] with branch [main]
    When we run [touch A B C D E F G] at [.]
    And we run [git nu status] at [.]
    Then stdout is
      """
      On branch main

      No commits yet

      Untracked files:
        (use "git add <file>..." to include in what will be committed)
      1	A
      2	B
      3	C
      4	D
      5	E
      6	F
      7	G

      nothing added to commit but untracked files present (use "git add" to track)
      """
    When we run [GITNU_DEBUG=1 git nu add 2-4 6] at [.]
    Then stdout is
      """
      git add B C D F
      """

  Scenario: Staging files using overlapping ranges
    Given a repo is init'd at [.] with branch [main]
    When we run [touch A B C D E F G] at [.]
    And we run [git nu status] at [.]
    And we run [GITNU_DEBUG=1 git nu add 2-4 3-5] at [.]
    Then stdout is
      """
      git add B C D C D E
      """

  Scenario: Staging files with numbers out of bounds
    # Unindexed numbers will appear as the number itself, since it does
    # not correspond to any file.
    Given a repo is init'd at [.] with branch [main]
    When we run [touch A B C] at [.]
    And we run [git nu status] at [.]
    And we run [GITNU_DEBUG=1 git nu add 2-5] at [.]
    Then stdout is
      """
      git add B C 4 5
      """

  Scenario: Ran from inner directory (not workspace root)
    # Both `gitnu status` and `gitnu add <files>` are ran from the same
    # directory, but that directory is not the workspace root
    Given a repo is init'd at [.] with branch [main]
    When we run [mkdir src] at [.]
    And we run [touch A B src/C src/D] at [.]
    And we run [git nu status] at [./src]
    And we run [GITNU_DEBUG=1 git nu add 2 3] at [./src]
    Then stdout is
      """
      git add ../B ./
      """

  Scenario: Stage from different directory as compared to Status
    # `gitnu status` is ran from a different directory than
    # `gitnu add <files>`
    Given a repo is init'd at [.] with branch [main]
    When we run [mkdir src] at [.]
    And we run [touch A B src/C src/D] at [.]
    And we run [git nu status] at [.]
    And we run [GITNU_DEBUG=1 git nu add 2 3] at [./src]
    Then stdout is
      """
      git add ../B ../src/
      """

  Scenario: Do not create a cache file if not ran in a git dir
    When we run [rm -rf blank] at [.]
    And we run [mkdir -p blank] at [.]
    And we run [git nu status] at [./blank]
    And we run [ls -lA] at [./blank]
    Then stdout is
      """
      total 0
      """

  Scenario: Do not parse numbers after -n in git log
    Given a repo is init'd at [.] with branch [main]
    When we run [touch A B C] at [.]
    And we run [git nu status] at [.]
    And we run [GITNU_DEBUG=1 git nu log -n 2 --oneline 3] at [.]
    Then stdout is
      """
      git log -n 2 --oneline C
      """

  Scenario: Git reset with a number will use the value on the right for renames
    # Running git reset with a number will make git-nu take the one on
    # the right.
    #
    # ```
    #   On branch main
    #   Changes to be committed:
    #   1       renamed:    A -> C
    # ```
    #
    # `C` is chosen to replace `1` because the file C actually exists.
    #
    # Moreover, running `git reset A` (and not git nu reset A) will give
    # the error "fatal: ambiguous argument 'A': unknown revision or..."
    # anyway
    Given a repo is init'd at [.] with branch [main]
    And there is a non-trivial commit at [.] on [A]
    When we run [mv A B] at [.]
    And we run [git nu status] at [.]
    Then stdout is
      """
      On branch main
      Changes not staged for commit:
        (use "git add/rm <file>..." to update what will be committed)
        (use "git restore <file>..." to discard changes in working directory)
      1	deleted:    A

      Untracked files:
        (use "git add <file>..." to include in what will be committed)
      2	B

      no changes added to commit (use "git add" and/or "git commit -a")
      """
    When we run [git nu add 1] at [.]
    And we run [git nu status] at [.]
    Then stdout is
      """
      On branch main
      Changes to be committed:
        (use "git restore --staged <file>..." to unstage)
      1	deleted:    A

      Untracked files:
        (use "git add <file>..." to include in what will be committed)
      2	B
      """
    When we run [git nu add 2] at [.]
    And we run [git nu status] at [.]
    Then stdout is
      """
      On branch main
      Changes to be committed:
        (use "git restore --staged <file>..." to unstage)
      1	renamed:    A -> B
      """
    When we run [GITNU_DEBUG=1 git nu reset 1] at [.]
    Then stdout is
      """
      git reset B
      """
    When we run [git nu reset 1] at [.]
    And we run [git nu status] at [.]
    Then stdout is
      """
      On branch main
      Changes to be committed:
        (use "git restore --staged <file>..." to unstage)
      1	deleted:    A

      Untracked files:
        (use "git add <file>..." to include in what will be committed)
      2	B
      """

  Scenario Outline: Shell return code matches vanilla git - inside a git repo
    Given a repo is init'd at [.] with branch [main]
    When we run [<vanilla>] at [.]
    Then exit code is <exit-code>
    When we run [<git-nu>] at [.]
    Then exit code is <exit-code>

    Examples:
      | vanilla               | git-nu                   | exit-code |
      | git stat              | git nu stat              |         1 |
      | git status --bad-flag | git nu status --bad-flag |       129 |

  Scenario Outline: Shell return code matches vanilla git - outside a git repo
    When we run [rm -rf blank] at [.]
    And we run [mkdir -p blank] at [.]
    When we run [<vanilla>] at [./blank]
    Then exit code is <exit-code>
    When we run [<git-nu>] at [./blank]
    Then exit code is <exit-code>

    Examples:
      | vanilla               | git-nu                   | exit-code |
      | git stat              | git nu stat              |         1 |
      | git status            | git nu status            |       128 |


  Scenario: Run gitnu from a different repository using the -C flag
    Given a repo is init'd at [./one] with branch [main]
    And a repo is init'd at [./two] with branch [main]
    And there is a non-trivial commit at [./one] on [gold]
    And there is a non-trivial commit at [./one] on [silver]
    When we run [cat gold] at [./one]
    When we run [echo 'content' >> gold] at [./one]
    When we run [git -C ../one nu status] at [./two]
    Then stdout is
      """
      On branch main
      Changes not staged for commit:
        (use "git add <file>..." to update what will be committed)
        (use "git restore <file>..." to discard changes in working directory)
      1	modified:   gold

      no changes added to commit (use "git add" and/or "git commit -a")
      """

  Scenario: gitnu add untracked
    Given a repo is init'd at [.] with branch [main]
    When we run [touch A] at [.]
    When we run [git nu status] at [.]
    Then stdout is
      """
      On branch main

      No commits yet

      Untracked files:
        (use "git add <file>..." to include in what will be committed)
      1	A

      nothing added to commit but untracked files present (use "git add" to track)
      """
    When we run [GITNU_DEBUG=1 git nu add 1] at [.]
    Then stdout is
      """
      git add A
      """

  Scenario: gitnu add modified
    Given a repo is init'd at [.] with branch [main]
    And there is a non-trivial commit at [.] on [A]
    When we run [echo 'content' >> A] at [.]
    When we run [git nu status] at [.]
    Then stdout is
      """
      On branch main
      Changes not staged for commit:
        (use "git add <file>..." to update what will be committed)
        (use "git restore <file>..." to discard changes in working directory)
      1	modified:   A

      no changes added to commit (use "git add" and/or "git commit -a")
      """
    When we run [GITNU_DEBUG=1 git nu add 1] at [.]
    Then stdout is
      """
      git add A
      """

  Scenario: gitnu add deleted
    Given a repo is init'd at [.] with branch [main]
    And there is a non-trivial commit at [.] on [A]
    When we run [rm A] at [.]
    When we run [git nu status] at [.]
    Then stdout is
      """
      On branch main
      Changes not staged for commit:
        (use "git add/rm <file>..." to update what will be committed)
        (use "git restore <file>..." to discard changes in working directory)
      1	deleted:    A

      no changes added to commit (use "git add" and/or "git commit -a")
      """
    When we run [GITNU_DEBUG=1 git nu add 1] at [.]
    Then stdout is
      """
      git add A
      """

  Scenario: gitnu add both modified
    Given a repo is init'd at [.] with branch [main]
    And there is a non-trivial commit at [.] on [A]
    When we run [git tag checkpoint] at [.]
    Given checkout at [.] a new branch [LEFT]
    And there is a non-trivial commit at [.] on [conflict_file]
    And checkout at [.] a new branch [RIGHT]
    When we run [git reset --hard checkpoint] at [.]
    Given there is a non-trivial commit at [.] on [conflict_file]
    # This is where the setup is complete.
    When we run [git diff LEFT] at [.]
    Then stdout matches regex
      """
      diff --git a\/conflict_file b\/conflict_file
      index [a-f0-9]{7}..[a-f0-9]{7} 100644
      --- a\/conflict_file
      \+\+\+ b\/conflict_file
      @@ -1 \+1 @@
      -[a-f0-9]{8}
      \\ No newline at end of file
      \+[a-f0-9]{8}
      \\ No newline at end of file
      """
    # Now we run the final assertions.
    When we run [git -c user.name=z -c user.email=z@z.z merge LEFT] at [.]
    Then inspect stderr
    Then stdout is
      """
      Auto-merging conflict_file
      CONFLICT (add/add): Merge conflict in conflict_file
      Automatic merge failed; fix conflicts and then commit the result.
      """
    When we run [git nu status] at [.]
    Then stdout is
      """
      On branch RIGHT
      You have unmerged paths.
        (fix conflicts and run "git commit")
        (use "git merge --abort" to abort the merge)

      Unmerged paths:
        (use "git add <file>..." to mark resolution)
      1	both added:      conflict_file

      no changes added to commit (use "git add" and/or "git commit -a")
      """
    When we run [GITNU_DEBUG=1 git nu add 1] at [.]
    Then stdout is
      """
      git add conflict_file
      """

  Scenario: As much as possible
    # This aims to cover every reachable case in one `gitnu status`
    # Note that this doesn't cover:
    #   1. merge conflict status
    #   2. detached head status
    Given a repo is init'd at [.] with branch [main]
    # deliberately leave out A
    And there is a non-trivial commit at [.] on [B]
    And there is a non-trivial commit at [.] on [C]
    And there is a non-trivial commit at [.] on [D]
    And there is a non-trivial commit at [.] on [E]
    # deliberately leave out F
    And there is a non-trivial commit at [.] on [G]
    And there is a non-trivial commit at [.] on [H]
    And there is a non-trivial commit at [.] on [I]
    # Modify A, B, G, F
    When we run [echo 'content' >> A] at [.]
    And we run [echo 'content' >> B] at [.]
    And we run [echo 'content' >> G] at [.]
    And we run [echo 'content' >> F] at [.]
    # Remove C
    And we run [rm C] at [.]
    # rename E and I
    And we run [mv E E_] at [.]
    And we run [mv I I_] at [.]
    # tyepchange D and H
    And we run [rm D H] at [.]
    And we run [ln -s A D] at [.]
    And we run [ln -s A H] at [.]
    # Stage some of them
    And we run [git add A B C D E E_] at [.]
    When we run [git nu status] at [.]
    Then stdout is
      """
      On branch main
      Changes to be committed:
        (use "git restore --staged <file>..." to unstage)
      1	new file:   A
      2	modified:   B
      3	deleted:    C
      4	typechange: D
      5	renamed:    E -> E_

      Changes not staged for commit:
        (use "git add/rm <file>..." to update what will be committed)
        (use "git restore <file>..." to discard changes in working directory)
      6	modified:   G
      7	typechange: H
      8	deleted:    I

      Untracked files:
        (use "git add <file>..." to include in what will be committed)
      9	F
      10	I_
      """
    When we run [GITNU_DEBUG=1 git nu add 1 2 3 4 5 6 7 8 9 10] at [.]
    Then stdout is
      """
      git add A B C D E_ G H I F I_
      """
