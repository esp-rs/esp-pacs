#[doc = "Register `BUS_TIMEOUT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BUS_TIMEOUT` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 14:29 - the timeout thres which bus access time, the timeout clk is lp_aon_fast"]
    #[inline(always)]
    pub fn lp_peri_timeout_thres(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 14) & 0xffff) as u16)
    }
    #[doc = "Bit 31 - enable lp bus timeout or not,when bus timeout, the ready will been force high by fsm 1: enable 0: disable"]
    #[inline(always)]
    pub fn lp_peri_timeout_protect_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 14:29 - the timeout thres which bus access time, the timeout clk is lp_aon_fast"]
    #[inline(always)]
    pub fn lp_peri_timeout_thres(&mut self) -> crate::FieldWriter<'_, BUS_TIMEOUT_SPEC, 16, u16> {
        <crate::FieldWriter<'_, BUS_TIMEOUT_SPEC, 16, u16>>::new(self, 14)
    }
    #[doc = "Bit 30 - clear lp bus timeout interrupt"]
    #[inline(always)]
    pub fn lp_peri_timeout_int_clear(&mut self) -> crate::BitWriter<'_, BUS_TIMEOUT_SPEC> {
        <crate::BitWriter<'_, BUS_TIMEOUT_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - enable lp bus timeout or not,when bus timeout, the ready will been force high by fsm 1: enable 0: disable"]
    #[inline(always)]
    pub fn lp_peri_timeout_protect_en(&mut self) -> crate::BitWriter<'_, BUS_TIMEOUT_SPEC> {
        <crate::BitWriter<'_, BUS_TIMEOUT_SPEC>>::new(self, 31)
    }
}
#[doc = "`BUS_TIMEOUT` register"]
pub struct BUS_TIMEOUT_SPEC;
unsafe impl crate::RegisterSpec for BUS_TIMEOUT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xbfff_c000;
}
