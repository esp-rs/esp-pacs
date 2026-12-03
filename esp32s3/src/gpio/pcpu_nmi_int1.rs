#[doc = "Register `PCPU_NMI_INT1` reader"]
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
    #[doc = "Bits 0:21 - GPIO PRO_CPU(not shielded) interrupt status register for GPIO32-53"]
    #[inline(always)]
    pub fn procpu_nmi_int1(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x003f_ffff)
    }
}
#[doc = "`PCPU_NMI_INT1` register"]
pub struct PCPU_NMI_INT1_SPEC;
unsafe impl crate::RegisterSpec for PCPU_NMI_INT1_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
