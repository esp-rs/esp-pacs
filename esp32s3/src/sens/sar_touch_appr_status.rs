#[doc = "Register `SAR_TOUCH_APPR_STATUS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:7 - touch current approach count of approach pad2"]
    #[inline(always)]
    pub fn sar_touch_approach_pad2_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - touch current approach count of approach pad1"]
    #[inline(always)]
    pub fn sar_touch_approach_pad1_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - touch current approach count of approach pad0"]
    #[inline(always)]
    pub fn sar_touch_approach_pad0_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31 - touch current approach count of slp pad"]
    #[inline(always)]
    pub fn sar_touch_slp_approach_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0xff) as u8)
    }
}
#[doc = "`SAR_TOUCH_APPR_STATUS` register"]
pub struct SAR_TOUCH_APPR_STATUS_SPEC;
unsafe impl crate::RegisterSpec for SAR_TOUCH_APPR_STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
