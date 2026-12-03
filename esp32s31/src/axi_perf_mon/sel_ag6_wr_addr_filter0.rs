#[doc = "Register `SEL_AG6_WR_ADDR_FILTER0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SEL_AG6_WR_ADDR_FILTER0` writer"]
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
    #[doc = "Bits 0:31 - Read addr filter of addr filter function for sel agent, no mask bit in addr will compare with addr filter, if compare result same will pass filter"]
    #[inline(always)]
    pub fn sel_ag6_wr_addr_filter0(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:31 - Read addr filter of addr filter function for sel agent, no mask bit in addr will compare with addr filter, if compare result same will pass filter"]
    #[inline(always)]
    pub fn sel_ag6_wr_addr_filter0(
        &mut self,
    ) -> crate::FieldWriter<'_, SEL_AG6_WR_ADDR_FILTER0_SPEC, 32, u32> {
        <crate::FieldWriter<'_, SEL_AG6_WR_ADDR_FILTER0_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`SEL_AG6_WR_ADDR_FILTER0` register"]
pub struct SEL_AG6_WR_ADDR_FILTER0_SPEC;
unsafe impl crate::RegisterSpec for SEL_AG6_WR_ADDR_FILTER0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
