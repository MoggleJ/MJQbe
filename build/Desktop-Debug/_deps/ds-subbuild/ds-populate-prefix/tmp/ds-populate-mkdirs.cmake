# Distributed under the OSI-approved BSD 3-Clause License.  See accompanying
# file Copyright.txt or https://cmake.org/licensing for details.

cmake_minimum_required(VERSION 3.5)

file(MAKE_DIRECTORY
  "/home/mogglej/Documents/Projets_persos/MJQbe/MJQbe/build/Desktop-Debug/_deps/ds-src"
  "/home/mogglej/Documents/Projets_persos/MJQbe/MJQbe/build/Desktop-Debug/_deps/ds-build"
  "/home/mogglej/Documents/Projets_persos/MJQbe/MJQbe/build/Desktop-Debug/_deps/ds-subbuild/ds-populate-prefix"
  "/home/mogglej/Documents/Projets_persos/MJQbe/MJQbe/build/Desktop-Debug/_deps/ds-subbuild/ds-populate-prefix/tmp"
  "/home/mogglej/Documents/Projets_persos/MJQbe/MJQbe/build/Desktop-Debug/_deps/ds-subbuild/ds-populate-prefix/src/ds-populate-stamp"
  "/home/mogglej/Documents/Projets_persos/MJQbe/MJQbe/build/Desktop-Debug/_deps/ds-subbuild/ds-populate-prefix/src"
  "/home/mogglej/Documents/Projets_persos/MJQbe/MJQbe/build/Desktop-Debug/_deps/ds-subbuild/ds-populate-prefix/src/ds-populate-stamp"
)

set(configSubDirs )
foreach(subDir IN LISTS configSubDirs)
    file(MAKE_DIRECTORY "/home/mogglej/Documents/Projets_persos/MJQbe/MJQbe/build/Desktop-Debug/_deps/ds-subbuild/ds-populate-prefix/src/ds-populate-stamp/${subDir}")
endforeach()
if(cfgdir)
  file(MAKE_DIRECTORY "/home/mogglej/Documents/Projets_persos/MJQbe/MJQbe/build/Desktop-Debug/_deps/ds-subbuild/ds-populate-prefix/src/ds-populate-stamp${cfgdir}") # cfgdir has leading slash
endif()
