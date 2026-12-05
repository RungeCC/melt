def "main release" [--output: path, --yes] {
  cargo build --target wasm32-unknown-unknown --release
  let release_path = if $output == null {
    "release/"
  } else {
    $output
  }
  print $"Write to ($release_path)\n"
  if not $yes and (input "Type YES to continue: ") != "YES" {
    print "Write cancelled.\n"
    exit -1
  }
  mkdir $release_path
  cp typst_package/* $release_path -r
  cp target/wasm32-unknown-unknown/release/melt.wasm $release_path
  cp LICENSE $release_path
  $"(open --raw README.md)\n(open --raw CHANGELOGS.md)" | save --force ($release_path | path join "README.md")
}

def "main clean" [--output: path, --cargo, --yes] {
  let release_path = if $output == null {
    "release/"
  } else {
    $output
  }
  print $"Clean ($release_path).\n"
  if not $yes and (input "Type YES to continue: ") != "YES" {
    print "Clean cancelled.\n"
    exit -1
  }
  if $cargo {
    cargo clean
  }
  rm -r $release_path
}

def "main publish" [
  version?: string,
  --release (-r),
  --local-typst-packages: path,
  --release-path: path,
  --delete-branch (-d),
  --push (-p),
  --origin: string,
  --yes
] {
  print $"Starting publish.\n"
  if not $yes and (input "Type YES to continue: ") != "YES" {
    print "Cancelled.\n"
    exit -1
  }

  let cwd = (pwd)
  let release_path = if $release_path == null {
    "release/"
  } else {
    $release_path
  }
  let package_dir = echo ($cwd) | path join $release_path

  let version = if $version == null {
    (open $"($package_dir)/typst.toml").package.version
  }
  let self = "melt"

  if $release {
    main release --yes=$yes
  }

  print $"Current version: ($version)"

  if $local_typst_packages == null {
    let tmp = (mktemp -d)
    cd $tmp
    gh repo fork https://github.com/typst/packages --clone --fork-name "typst-packages" -- --depth 1 --single-branch
    cd typst-packages
  } else {
    cd $local_typst_packages
  }

  print $"Typst packages: (pwd)"

  let branch = $"($self)-($version)"
  let dir = $"packages/preview/($self)/($version)"

  print $dir

  if not $yes and (input "Type YES to continue: ") != "YES" {
    print "Cancelled.\n"
    exit -1
  }

  git branch $branch
  git checkout $branch
  mkdir $dir
  cp -r ($"($package_dir)/*" | into glob) $dir
  git add $dir
  git commit -m $"($self):($version)"

  if $push {
    let origin = if $origin == null {
      "origin"
    } else {
      $origin
    }
    git push --set-upstream $origin $branch
  }

  if $delete_branch {
    git checkout main
    git branch -D $branch
  }

  cd $cwd
}

def "main test" [--update (-u)] {
  main release --yes
  if $update {
    tinymist test tests/main.typ --root . --font-path fonts --ignore-system-fonts --update
  } else {
    tinymist test tests/main.typ --root . --font-path fonts --ignore-system-fonts
  }
}

def main [] {
  print "no effect, use `release`, `test` or `publish`"
}

def "main help" [] {
  print "release  [--output path] [--yes]"
  print "test     [--update]"
  print "publish  [version] [--release] [--local-typst-packages path] [--yes]"
  print "clean    [--output path] [--cargo] [--yes]"
}
