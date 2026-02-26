file(REMOVE_RECURSE
  "../../qml/MJQbe/Constants.qml"
  "../../qml/MJQbe/DirectoryFontLoader.qml"
  "../../qml/MJQbe/EventListModel.qml"
  "../../qml/MJQbe/EventListSimulator.qml"
)

# Per-language clean rules from dependency scanning.
foreach(lang )
  include(CMakeFiles/MJQbe_tooling.dir/cmake_clean_${lang}.cmake OPTIONAL)
endforeach()
