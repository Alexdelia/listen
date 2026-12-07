{
  pkgs,
  packageList ? [ ],
}:
pkgs.python3.withPackages (
  pythonPackageSet:
  [
    pythonPackageSet.coverage
    pythonPackageSet.pytest
  ]
  ++ packageList
)
