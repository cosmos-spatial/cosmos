//! 相关输入的固定有序字段；首个放不下的整行立即结束。

use crate::{FormationFailure as F, facts::*};
use super::{storage::{Cursor, Line}, append::{optional_enum, optional_number}, context::copy_number_fact,
    mapping_context::{map_input, map_property_domain, map_property_coverage, map_graph_origin_carrier, map_graph_reference_kind}, text::*};

/// 借用匹配所有变体，分类按值重建、NumberFact经共用叶复制。
/// 不复制完整Input，不建立字段表/迭代器/回调；时间O(k)、额外空间O(1)。
pub(crate) fn form_input(input: &Input, cursor: &mut Cursor<'_>, line: &mut Line) -> Result<bool, F> {
    let mut text = map_input(input);
    let mut number;
    let mut step;
        step = optional_enum(cursor, line, LABEL_INPUT, text);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
    match input {
        Input::PointSet { points } => {
            return optional_number(cursor, line, LABEL_POINT_SET_COUNT, copy_number_fact(points));
        }
        Input::GraphTopology { old_vertices, new_vertices, old_edges, new_edges, vertex_permutation_len, edge_permutation_len } => {
        number = copy_number_fact(old_vertices);
        step = optional_number(cursor, line, LABEL_OLD_VERTICES, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        number = copy_number_fact(new_vertices);
        step = optional_number(cursor, line, LABEL_NEW_VERTICES, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        number = copy_number_fact(old_edges);
        step = optional_number(cursor, line, LABEL_OLD_EDGES, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        number = copy_number_fact(new_edges);
        step = optional_number(cursor, line, LABEL_NEW_EDGES, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        number = copy_number_fact(vertex_permutation_len);
        step = optional_number(cursor, line, LABEL_VERTEX_PERMUTATION_LEN, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        number = copy_number_fact(edge_permutation_len);
        step = optional_number(cursor, line, LABEL_EDGE_PERMUTATION_LEN, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        }
        Input::GraphOrigins { vertices, edges, original_count, vertex_occurrences, edge_occurrences } => {
        number = copy_number_fact(vertices);
        step = optional_number(cursor, line, LABEL_VERTICES, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        number = copy_number_fact(edges);
        step = optional_number(cursor, line, LABEL_EDGES, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        number = copy_number_fact(original_count);
        step = optional_number(cursor, line, LABEL_ORIGINAL_COUNT, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        number = copy_number_fact(vertex_occurrences);
        step = optional_number(cursor, line, LABEL_VERTEX_OCCURRENCES, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        number = copy_number_fact(edge_occurrences);
        step = optional_number(cursor, line, LABEL_EDGE_OCCURRENCES, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        }
        Input::GraphProperty { domain, coverage, domain_len, values_len, presence_len } => {
            let domain_value = match domain {
                PropertyDomain::Vertex => PropertyDomain::Vertex,
                PropertyDomain::Edge => PropertyDomain::Edge,
            };
            text = map_property_domain(domain_value);
        step = optional_enum(cursor, line, LABEL_PROPERTY_DOMAIN, text);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
            let coverage_value = match coverage {
                PropertyCoverage::Full => PropertyCoverage::Full,
                PropertyCoverage::Partial => PropertyCoverage::Partial,
            };
            text = map_property_coverage(coverage_value);
        step = optional_enum(cursor, line, LABEL_PROPERTY_COVERAGE, text);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        number = copy_number_fact(domain_len);
        step = optional_number(cursor, line, LABEL_DOMAIN_LEN, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        number = copy_number_fact(values_len);
        step = optional_number(cursor, line, LABEL_PROPERTY_VALUES_LEN, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        number = copy_number_fact(presence_len);
        step = optional_number(cursor, line, LABEL_PROPERTY_PRESENCE_LEN, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        }
        Input::SourceTree { source_occurrences, nodes, parents_len, bitmap_bytes } => {
        number = copy_number_fact(source_occurrences);
        step = optional_number(cursor, line, LABEL_SOURCE_OCCURRENCES, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        number = copy_number_fact(nodes);
        step = optional_number(cursor, line, LABEL_NODES, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        number = copy_number_fact(parents_len);
        step = optional_number(cursor, line, LABEL_PARENTS_LEN, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        number = copy_number_fact(bitmap_bytes);
        step = optional_number(cursor, line, LABEL_BITMAP_BYTES, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        }
        Input::NaturalPair { left_bits, right_bits, left_limbs, right_limbs, output_bit_limit, output_slots, initialized_slots } => {
        number = copy_number_fact(left_bits);
        step = optional_number(cursor, line, LABEL_LEFT_BITS, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        number = copy_number_fact(right_bits);
        step = optional_number(cursor, line, LABEL_RIGHT_BITS, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        number = copy_number_fact(left_limbs);
        step = optional_number(cursor, line, LABEL_LEFT_LIMBS, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        number = copy_number_fact(right_limbs);
        step = optional_number(cursor, line, LABEL_RIGHT_LIMBS, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        number = copy_number_fact(output_bit_limit);
        step = optional_number(cursor, line, LABEL_OUTPUT_BIT_LIMIT, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        number = copy_number_fact(output_slots);
        step = optional_number(cursor, line, LABEL_OUTPUT_SLOTS, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        number = copy_number_fact(initialized_slots);
        step = optional_number(cursor, line, LABEL_INITIALIZED_SLOTS, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        }
        Input::GraphEndpoints { declared_vertices, sources_len, targets_len } => {
        number = copy_number_fact(declared_vertices);
        step = optional_number(cursor, line, LABEL_DECLARED_VERTICES, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        number = copy_number_fact(sources_len);
        step = optional_number(cursor, line, LABEL_SOURCES_LEN, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        number = copy_number_fact(targets_len);
        step = optional_number(cursor, line, LABEL_TARGETS_LEN, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        }
        Input::GraphOriginColumn { carrier, carrier_count, original_count, offsets_len, targets_len } => {
            let carrier_value = match carrier {
                GraphOriginCarrier::Vertex => GraphOriginCarrier::Vertex,
                GraphOriginCarrier::Edge => GraphOriginCarrier::Edge,
            };
            text = map_graph_origin_carrier(carrier_value);
        step = optional_enum(cursor, line, LABEL_ORIGIN_CARRIER, text);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        number = copy_number_fact(carrier_count);
        step = optional_number(cursor, line, LABEL_CARRIER_COUNT, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        number = copy_number_fact(original_count);
        step = optional_number(cursor, line, LABEL_ORIGINAL_COUNT, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        number = copy_number_fact(offsets_len);
        step = optional_number(cursor, line, LABEL_OFFSETS_LEN, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        number = copy_number_fact(targets_len);
        step = optional_number(cursor, line, LABEL_ORIGIN_TARGETS_LEN, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        }
        Input::GraphReferenceColumn { kind, carrier_count, target_count, values_len, presence_len } => {
            let kind_value = match kind {
                GraphReferenceKind::EdgeToVertexFull => GraphReferenceKind::EdgeToVertexFull,
                GraphReferenceKind::VertexToEdgePartial => GraphReferenceKind::VertexToEdgePartial,
            };
            text = map_graph_reference_kind(kind_value);
        step = optional_enum(cursor, line, LABEL_REFERENCE_KIND, text);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        number = copy_number_fact(carrier_count);
        step = optional_number(cursor, line, LABEL_CARRIER_COUNT, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        number = copy_number_fact(target_count);
        step = optional_number(cursor, line, LABEL_TARGET_COUNT, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        number = copy_number_fact(values_len);
        step = optional_number(cursor, line, LABEL_VALUES_LEN, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        number = copy_number_fact(presence_len);
        step = optional_number(cursor, line, LABEL_PRESENCE_LEN, number);
        match step {
            Ok(true) => {}
            Ok(false) => return Ok(false),
            Err(_) => return step,
        }
        }
        Input::Unavailable | Input::NotApplicable => {}
    }
    Ok(true)
}
