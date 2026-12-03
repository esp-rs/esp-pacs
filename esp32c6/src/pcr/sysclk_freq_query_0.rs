#[doc = "Register `SYSCLK_FREQ_QUERY_0` reader"]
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
    #[doc = "Bits 0:7 - This field indicates the frequency(MHz) of FOSC."]
    #[inline(always)]
    pub fn fosc_freq(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:17 - This field indicates the frequency(MHz) of SPLL."]
    #[inline(always)]
    pub fn pll_freq(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 8) & 0x03ff) as u16)
    }
}
#[doc = "`SYSCLK_FREQ_QUERY_0` register"]
pub struct SYSCLK_FREQ_QUERY_0_SPEC;
unsafe impl crate::RegisterSpec for SYSCLK_FREQ_QUERY_0_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
    const RESET_VALUE: u32 = 0x0001_e014;
}
