use ohos_xcomponent_sys::{OH_NativeXComponent_TouchEvent, OH_NativeXComponent_TouchPoint};

use crate::{EventSource, TouchEvent, TouchPointTool};

#[derive(Debug, Clone)]
pub struct TouchEventData {
    /// Native input source of the triggering contact, captured during dispatch.
    /// Defaults to [`EventSource::Unknown`] if the query fails or the event
    /// was converted from a raw touch struct without a live component.
    pub source: EventSource,
    pub id: i32,
    pub screen_x: f32,
    pub screen_y: f32,
    pub x: f32,
    pub y: f32,
    pub event_type: TouchEvent,
    pub size: f64,
    pub force: f32,
    pub device_id: i64,
    pub timestamp: i64,
    pub touch_points: Vec<TouchPointData>,
    pub num_points: u32,
}

impl Default for TouchEventData {
    fn default() -> Self {
        Self {
            source: EventSource::Unknown,
            id: 0,
            screen_x: 0.0,
            screen_y: 0.0,
            x: 0.0,
            y: 0.0,
            event_type: TouchEvent::Unknown,
            size: 0.0,
            force: 0.0,
            device_id: 0,
            timestamp: 0,
            touch_points: vec![TouchPointData::default(); 10],
            num_points: 0,
        }
    }
}

impl From<TouchEventData> for OH_NativeXComponent_TouchEvent {
    fn from(value: TouchEventData) -> Self {
        let default_value = OH_NativeXComponent_TouchPoint {
            id: 0,
            screenX: 0.0,
            screenY: 0.0,
            x: 0.0,
            y: 0.0,
            type_: 0,
            size: 0.0,
            force: 0.0,
            timeStamp: 0,
            isPressed: false,
        };
        let mut touch_points = [default_value; 10];

        for (i, point) in value.touch_points.iter().take(10).enumerate() {
            touch_points[i] = point.clone().into();
        }

        OH_NativeXComponent_TouchEvent {
            id: value.id,
            screenX: value.screen_x,
            screenY: value.screen_y,
            x: value.x,
            y: value.y,
            type_: value.event_type.into(),
            size: value.size,
            force: value.force,
            deviceId: value.device_id,
            timeStamp: value.timestamp,
            touchPoints: touch_points,
            numPoints: value.num_points,
        }
    }
}

impl From<OH_NativeXComponent_TouchEvent> for TouchEventData {
    fn from(value: OH_NativeXComponent_TouchEvent) -> Self {
        let count = value.touchPoints.len().min(value.numPoints as usize);
        let mut touch_points = Vec::with_capacity(count);
        for point in &value.touchPoints[..count] {
            touch_points.push(TouchPointData {
                id: point.id,
                screen_x: point.screenX,
                screen_y: point.screenY,
                x: point.x,
                y: point.y,
                event_type: point.type_.into(),
                size: point.size,
                force: point.force,
                timestamp: point.timeStamp,
                is_pressed: point.isPressed,
                event_tool_type: TouchPointTool::Unknown,
                tilt_x: None,
                tilt_y: None,
            });
        }

        Self {
            source: EventSource::Unknown,
            id: value.id,
            screen_x: value.screenX,
            screen_y: value.screenY,
            x: value.x,
            y: value.y,
            event_type: value.type_.into(),
            size: value.size,
            force: value.force,
            device_id: value.deviceId,
            timestamp: value.timeStamp,
            touch_points,
            num_points: count as u32,
        }
    }
}

#[derive(Debug, Clone)]
pub struct TouchPointData {
    pub id: i32,
    pub screen_x: f32,
    pub screen_y: f32,
    pub x: f32,
    pub y: f32,
    pub event_type: TouchEvent,
    pub size: f64,
    pub force: f32,
    pub timestamp: i64,
    pub is_pressed: bool,
    pub event_tool_type: TouchPointTool,
    /// Native pen tilt in degrees, when supplied by XComponent.
    pub tilt_x: Option<f32>,
    pub tilt_y: Option<f32>,
}

impl Default for TouchPointData {
    fn default() -> Self {
        Self {
            id: 0,
            screen_x: 0.0,
            screen_y: 0.0,
            x: 0.0,
            y: 0.0,
            event_type: TouchEvent::Unknown,
            size: 0.0,
            force: 0.0,
            timestamp: 0,
            is_pressed: false,
            event_tool_type: TouchPointTool::Unknown,
            tilt_x: None,
            tilt_y: None,
        }
    }
}

impl From<TouchPointData> for OH_NativeXComponent_TouchPoint {
    fn from(value: TouchPointData) -> Self {
        OH_NativeXComponent_TouchPoint {
            id: value.id,
            screenX: value.screen_x,
            screenY: value.screen_y,
            x: value.x,
            y: value.y,
            type_: value.event_type.into(),
            size: value.size,
            force: value.force,
            timeStamp: value.timestamp,
            isPressed: value.is_pressed,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_touch_does_not_guess_source_from_contact_id() {
        let event = TouchEventData {
            source: EventSource::Mouse,
            id: 1001,
            num_points: 1,
            ..Default::default()
        };
        let raw = OH_NativeXComponent_TouchEvent::from(event);
        let snapshot = TouchEventData::from(raw);
        assert_eq!(snapshot.id, 1001);
        assert_eq!(snapshot.source, EventSource::Unknown);
        assert_eq!(snapshot.touch_points.len(), 1);
    }

    #[test]
    fn raw_contact_count_is_bounded_by_native_storage() {
        let mut raw = OH_NativeXComponent_TouchEvent::from(TouchEventData::default());
        raw.numPoints = u32::MAX;
        let capacity = raw.touchPoints.len();
        let snapshot = TouchEventData::from(raw);
        assert_eq!(snapshot.num_points as usize, capacity);
        assert_eq!(snapshot.touch_points.len(), capacity);
    }
}
