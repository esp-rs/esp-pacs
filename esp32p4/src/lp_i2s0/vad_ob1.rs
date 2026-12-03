#[doc = "Register `VAD_OB1` reader"]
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
    #[doc = "Bits 0:15 - Reg max signal1 observe"]
    #[inline(always)]
    pub fn max_signal1_ob(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - Reg max signal2 observe"]
    #[inline(always)]
    pub fn max_signal2_ob(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
#[doc = "`VAD_OB1` register"]
pub struct VAD_OB1_SPEC;
unsafe impl crate::RegisterSpec for VAD_OB1_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
