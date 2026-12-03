#[doc = "Register `LPCPU_STS` reader"]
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
    #[doc = "Bits 0:3 - current power state register for lpcpu"]
    #[inline(always)]
    pub fn lpcpu_cur_st(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bit 4 - 1:lpcpu current in power on mode 0:lpcpu not in power on mode"]
    #[inline(always)]
    pub fn lpcpu_in_power_on(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - 1:lpcpu stall not ready 0:lpcpu stall ready"]
    #[inline(always)]
    pub fn lpcpu_stall_rdy(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - 1:lpcpu stall waiti ready 0:lpcpu stall waiti ready"]
    #[inline(always)]
    pub fn lpcpu_waiti_rdy(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
}
#[doc = "`LPCPU_STS` register"]
pub struct LPCPU_STS_SPEC;
unsafe impl crate::RegisterSpec for LPCPU_STS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
    const RESET_VALUE: u32 = 0x04;
}
