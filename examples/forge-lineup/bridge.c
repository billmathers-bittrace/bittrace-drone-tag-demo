#include "graph.h"
#include <stddef.h>
#include <stdint.h>

#if BT_GRAPH_INPUT_BYTES != 8 || BT_GRAPH_HEADS != 1
#error "This example requires the single-head, one-i64 public lineup export"
#endif

int drone_tag_lineup_ready(const uint8_t *input, size_t length) {
    bt_graph_result result;
    if (length != 8 || bt_graph_infer(input, length, &result) != 1 || result.target > 1) {
        return -1;
    }
    return (int)result.target;
}
