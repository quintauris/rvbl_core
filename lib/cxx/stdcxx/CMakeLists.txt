#[[
  Copyright 2026 Quintauris GmbH
  Licensed under the Apache License, Version 2.0 (the "License").
  https://www.apache.org/licenses/LICENSE-2.0
]]

rvbl_interface_library(
  NAME
  cxx
  SOURCES
  "${CMAKE_CURRENT_LIST_DIR}/include/rvbl/cxx/cstdint"
  "${CMAKE_CURRENT_LIST_DIR}/include/rvbl/cxx/cstddef"
  INCLUDES
  "${CMAKE_CURRENT_LIST_DIR}/include"
  "${CMAKE_CURRENT_LIST_DIR}/include/rvbl/cxx"
  LIBRARIES
  type_cxx)
