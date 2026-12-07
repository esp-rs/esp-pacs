#[doc = "Register `SLP_WAKEUP_CNTL7` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SLP_WAKEUP_CNTL7` writer"]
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
    #[doc = "Bit 15 - need_des"]
    #[inline(always)]
    pub fn ana_wait_clk_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bits 16:31 - need_des"]
    #[inline(always)]
    pub fn ana_wait_target(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 15 - need_des"]
    #[inline(always)]
    pub fn ana_wait_clk_sel(&mut self) -> crate::BitWriter<'_, SLP_WAKEUP_CNTL7_SPEC> {
        <crate::BitWriter<'_, SLP_WAKEUP_CNTL7_SPEC>>::new(self, 15)
    }
    #[doc = "Bits 16:31 - need_des"]
    #[inline(always)]
    pub fn ana_wait_target(&mut self) -> crate::FieldWriter<'_, SLP_WAKEUP_CNTL7_SPEC, 16, u16> {
        <crate::FieldWriter<'_, SLP_WAKEUP_CNTL7_SPEC, 16, u16>>::new(self, 16)
    }
}
#[doc = "`SLP_WAKEUP_CNTL7` register"]
pub struct SLP_WAKEUP_CNTL7_SPEC;
unsafe impl crate::RegisterSpec for SLP_WAKEUP_CNTL7_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0001_0000;
}
