use super::{CONTROL, Opaque, disjoint, span, with_input, work};
use crate::{
    abi::{ExactContour, ExactFragment, Handle, KIND_REGION, KIND_WIRE, MAX_EXACT_WORDS, MAX_FRAGMENTS},
    context::Context,
    exact::{self, Mode},
    status::{ARGUMENT, LIMIT, Result, Status},
};

struct Input {
    fragments: *const ExactFragment,
    fragment_count: u32,
    contours: *const ExactContour,
    contour_count: u32,
    words: *const u32,
    word_count: u32,
}

macro_rules! exact_entry {
    ($name:ident, $mode:ident) => {
        /// Safety：C 头约定的有效独占上下文、互斥输出和三个已初始化的只读数组。
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            ctx: *mut Opaque, fragments: *const ExactFragment, fragment_count: u32,
            contours: *const ExactContour, contour_count: u32, words: *const u32,
            word_count: u32, out: *mut Handle,
        ) -> Status {
            let input = Input { fragments, fragment_count, contours, contour_count, words, word_count };
            // Safety：直接转交入口的 C 指针、借用和有效上下文前件。
            unsafe { publish(ctx, input, out, || Ok(Mode::$mode)) }
        }
    };
}

exact_entry!(cosmos_v1_region_exact, LegacyRegion);
exact_entry!(cosmos_v1_wire_exact, LegacyWire);

/// Safety：C 头约定的有效独占上下文、互斥输出和三个已初始化的只读数组。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cosmos_v1_from_curves(
    ctx: *mut Opaque, kind: u32, fragments: *const ExactFragment, fragment_count: u32,
    contours: *const ExactContour, contour_count: u32, words: *const u32,
    word_count: u32, out: *mut Handle,
) -> Status {
    let input = Input { fragments, fragment_count, contours, contour_count, words, word_count };
    // Safety：直接转交入口的 C 指针、借用和有效上下文前件。
    unsafe {
        publish(ctx, input, out, || match kind {
            KIND_REGION => Ok(Mode::CurveRegion),
            KIND_WIRE => Ok(Mode::CurveWire),
            _ => Err(ARGUMENT),
        })
    }
}

/// Safety：活上下文独占，数组及输出满足实际对齐、长度及初始化前件。
unsafe fn publish(
    ctx: *mut Opaque, input: Input, out: *mut Handle, mode: impl FnOnce() -> Result<Mode>,
) -> Status {
    // Safety：长度、地址及互斥范围核验结束后才借用 C 数组。发布成功后才写输出。
    unsafe {
        work(ctx, |context| {
            let mode = mode()?;
            let Input { fragments, fragment_count, contours, contour_count, words, word_count } = input;
            let fragment_count = fragment_count as usize;
            let contour_count = contour_count as usize;
            let word_count = word_count as usize;
            if fragment_count > MAX_FRAGMENTS || contour_count > MAX_FRAGMENTS || word_count > MAX_EXACT_WORDS {
                return Err(LIMIT);
            }
            let ranges = [
                span(ctx.cast::<Context>(), 1)?,
                span(fragments, fragment_count)?,
                span(contours, contour_count)?,
                span(words, word_count)?,
                span(out, 1)?,
            ];
            for (index, range) in ranges.iter().enumerate() {
                for preceding in &ranges[..index] {
                    disjoint(preceding, range)?;
                }
            }
            context.has_room()?;
            let object = with_input(fragments, fragment_count, |fragments| {
                with_input(contours, contour_count, |contours| {
                    with_input(words, word_count, |words| {
                        exact::build(context, fragments, contours, words, mode, CONTROL)
                    })
                })
            })?;
            out.write(context.publish_work(object, CONTROL)?);
            Ok(())
        })
    }
}
