#[doc = "Register `SRM_STATUS` reader"]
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
    #[doc = "Bits 0:1 - Reserved."]
    #[inline(always)]
    pub fn srm_rx_dscr_sample_state(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - Reserved."]
    #[inline(always)]
    pub fn srm_rx_scan_state(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5 - Reserved."]
    #[inline(always)]
    pub fn srm_tx_dscr_sample_state(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:8 - Reserved."]
    #[inline(always)]
    pub fn srm_tx_scan_state(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 7) as u8)
    }
}
#[doc = "`SRM_STATUS` register"]
pub struct SRM_STATUS_SPEC;
unsafe impl crate::RegisterSpec for SRM_STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
