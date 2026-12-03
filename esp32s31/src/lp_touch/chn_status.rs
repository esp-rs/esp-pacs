#[doc = "Register `CHN_STATUS` reader"]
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
    #[doc = "Bits 0:14 - need_des"]
    #[inline(always)]
    pub fn pad_active(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x7fff) as u16)
    }
    #[doc = "Bit 15 - need_des"]
    #[inline(always)]
    pub fn meas_done(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bits 16:19 - need_des"]
    #[inline(always)]
    pub fn scan_curr(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0x0f) as u8)
    }
}
#[doc = "`CHN_STATUS` register"]
pub struct CHN_STATUS_SPEC;
unsafe impl crate::RegisterSpec for CHN_STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
    const RESET_VALUE: u32 = 0x000f_0000;
}
