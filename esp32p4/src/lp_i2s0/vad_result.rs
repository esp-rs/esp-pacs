#[doc = "Register `VAD_RESULT` reader"]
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
    #[doc = "Bit 0 - Reg vad flag observe signal"]
    #[inline(always)]
    pub fn vad_flag(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Reg energy enough observe signal"]
    #[inline(always)]
    pub fn energy_enough(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
}
#[doc = "`VAD_RESULT` register"]
pub struct VAD_RESULT_SPEC;
unsafe impl crate::RegisterSpec for VAD_RESULT_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
