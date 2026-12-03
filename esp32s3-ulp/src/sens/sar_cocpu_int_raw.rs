#[doc = "Register `SAR_COCPU_INT_RAW` reader"]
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
    #[doc = "Bit 0 - int from touch done"]
    #[inline(always)]
    pub fn sar_cocpu_touch_done_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - int from touch inactive"]
    #[inline(always)]
    pub fn sar_cocpu_touch_inactive_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - int from touch active"]
    #[inline(always)]
    pub fn sar_cocpu_touch_active_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - int from saradc1"]
    #[inline(always)]
    pub fn sar_cocpu_saradc1_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - int from saradc2"]
    #[inline(always)]
    pub fn sar_cocpu_saradc2_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - int from tsens"]
    #[inline(always)]
    pub fn sar_cocpu_tsens_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - int from start"]
    #[inline(always)]
    pub fn sar_cocpu_start_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - int from software"]
    #[inline(always)]
    pub fn sar_cocpu_sw_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - int from super watch dog"]
    #[inline(always)]
    pub fn sar_cocpu_swd_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - int from timeout done"]
    #[inline(always)]
    pub fn sar_cocpu_touch_timeout_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - int from approach loop done"]
    #[inline(always)]
    pub fn sar_cocpu_touch_approach_loop_done_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - int from touch scan done"]
    #[inline(always)]
    pub fn sar_cocpu_touch_scan_done_int_raw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
}
#[doc = "`SAR_COCPU_INT_RAW` register"]
pub struct SAR_COCPU_INT_RAW_SPEC;
unsafe impl crate::RegisterSpec for SAR_COCPU_INT_RAW_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
