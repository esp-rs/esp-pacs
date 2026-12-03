#[doc = "Register `STATUS_15` reader"]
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
    #[doc = "Bits 0:15 - need_des"]
    #[inline(always)]
    pub fn slp_data(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:18 - need_des"]
    #[inline(always)]
    pub fn slp_debounce_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 7) as u8)
    }
    #[doc = "Bits 19:22 - need_des"]
    #[inline(always)]
    pub fn slp_nn_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 19) & 0x0f) as u8)
    }
}
#[doc = "`STATUS_15` register"]
pub struct STATUS_15_SPEC;
unsafe impl crate::RegisterSpec for STATUS_15_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
    const RESET_VALUE: u32 = 0xffff;
}
