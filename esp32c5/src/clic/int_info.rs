#[doc = "Register `INT_INFO` reader"]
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
    #[doc = "Bits 0:12 - The number of interrupt sources."]
    #[inline(always)]
    pub fn num_int(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x1fff) as u16)
    }
    #[doc = "Bits 13:20 - The lower 4 bits are the modified version of the hardware implementation; the upper 4 bits are the CLIC architecture version information."]
    #[inline(always)]
    pub fn version(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 13) & 0xff) as u8)
    }
    #[doc = "Bits 21:28 - The effective bits of priority in the CLICINTCTL register."]
    #[inline(always)]
    pub fn ctlbits(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 21) & 0xff) as u8)
    }
}
#[doc = "`INT_INFO` register"]
pub struct INT_INFO_SPEC;
unsafe impl crate::RegisterSpec for INT_INFO_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
