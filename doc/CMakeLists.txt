#[[
  Copyright 2026 Quintauris GmbH
  Licensed under the Apache License, Version 2.0 (the "License").
  https://www.apache.org/licenses/LICENSE-2.0
]]

cmake_minimum_required(VERSION 3.28)
project(machine_doc)

include(../../core/cmake/support.cmake)

csbl_layer_documentation(
  SOURCE_DIR ${CMAKE_CURRENT_SOURCE_DIR} TARGET_DIR
  ${CMAKE_CURRENT_SOURCE_DIR}/html CSBL_ROOT ${CMAKE_CURRENT_SOURCE_DIR}/../..)
