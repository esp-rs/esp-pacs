#[doc = "Register `FSM` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `FSM` writer"]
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
    #[doc = "Bits 7:11 - The lock delay time of SPI0/1 arbiter by spi0_slv_st, after PER is sent by SPI1."]
    #[inline(always)]
    pub fn lock_delay_time(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 7) & 0x1f) as u8)
    }
    #[doc = "Bit 12 - The lock enable for FLASH to lock spi0 trans req.1: Enable. 0: Disable."]
    #[inline(always)]
    pub fn flash_lock_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - The lock enable for external RAM to lock spi0 trans req.1: Enable. 0: Disable."]
    #[inline(always)]
    pub fn sram_lock_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 7:11 - The lock delay time of SPI0/1 arbiter by spi0_slv_st, after PER is sent by SPI1."]
    #[inline(always)]
    pub fn lock_delay_time(&mut self) -> crate::FieldWriter<'_, FSM_SPEC, 5> {
        <crate::FieldWriter<'_, FSM_SPEC, 5>>::new(self, 7)
    }
    #[doc = "Bit 12 - The lock enable for FLASH to lock spi0 trans req.1: Enable. 0: Disable."]
    #[inline(always)]
    pub fn flash_lock_en(&mut self) -> crate::BitWriter<'_, FSM_SPEC> {
        <crate::BitWriter<'_, FSM_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - The lock enable for external RAM to lock spi0 trans req.1: Enable. 0: Disable."]
    #[inline(always)]
    pub fn sram_lock_en(&mut self) -> crate::BitWriter<'_, FSM_SPEC> {
        <crate::BitWriter<'_, FSM_SPEC>>::new(self, 13)
    }
}
#[doc = "`FSM` register"]
pub struct FSM_SPEC;
unsafe impl crate::RegisterSpec for FSM_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0200;
}
