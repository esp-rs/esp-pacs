#[doc = "Register `CALI_STS` reader"]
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
    #[doc = "Bits 0:2 - current power state register for cali"]
    #[inline(always)]
    pub fn cali_cur_st(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bit 3 - 1:cali current in power on mode 0:cali not in power on mode"]
    #[inline(always)]
    pub fn cali_in_power_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
}
#[doc = "`CALI_STS` register"]
pub struct CALI_STS_SPEC;
unsafe impl crate::RegisterSpec for CALI_STS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
    const RESET_VALUE: u32 = 0x04;
}
