#[doc = "Register `APPWR_STS` reader"]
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
    #[doc = "Bits 0:3 - current power state register for apsys"]
    #[inline(always)]
    pub fn appwr_cur_st(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bit 4 - 1:apsys current in power on mode 0:apsys not in power on mode"]
    #[inline(always)]
    pub fn apsys_in_power_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
}
#[doc = "`APPWR_STS` register"]
pub struct APPWR_STS_SPEC;
unsafe impl crate::RegisterSpec for APPWR_STS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
    const RESET_VALUE: u32 = 0x06;
}
