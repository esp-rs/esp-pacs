#[doc = "Register `PCPU_NMI_INT` reader"]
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
    #[doc = "Bits 0:25 - GPIO PRO_CPU(not shielded) interrupt status register for GPIO0-25"]
    #[inline(always)]
    pub fn procpu_nmi_int(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x03ff_ffff)
    }
}
#[doc = "`PCPU_NMI_INT` register"]
pub struct PCPU_NMI_INT_SPEC;
unsafe impl crate::RegisterSpec for PCPU_NMI_INT_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
