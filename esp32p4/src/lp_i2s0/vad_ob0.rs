#[doc = "Register `VAD_OB0` reader"]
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
    #[doc = "Bits 0:7 - Reg silent count observe"]
    #[inline(always)]
    pub fn speech_count_ob(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Reg speech count observe"]
    #[inline(always)]
    pub fn silent_count_ob(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:31 - Reg max signal0 observe"]
    #[inline(always)]
    pub fn max_signal0_ob(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
#[doc = "`VAD_OB0` register"]
pub struct VAD_OB0_SPEC;
unsafe impl crate::RegisterSpec for VAD_OB0_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
