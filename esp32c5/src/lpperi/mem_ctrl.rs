#[doc = "Register `MEM_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `MEM_CTRL` writer"]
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
    #[doc = "Bit 1 - latch uart wakeup event"]
    #[inline(always)]
    pub fn uart_wakeup_flag(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 29 - enable uart wakeup not not"]
    #[inline(always)]
    pub fn uart_wakeup_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - force off uart memory"]
    #[inline(always)]
    pub fn uart_mem_force_pd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - force on uart memory"]
    #[inline(always)]
    pub fn uart_mem_force_pu(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - clear uart wakeup latch 1: clear 0: no operation"]
    #[inline(always)]
    pub fn uart_wakeup_flag_clr(&mut self) -> crate::BitWriter<'_, MEM_CTRL_SPEC> {
        <crate::BitWriter<'_, MEM_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - latch uart wakeup event"]
    #[inline(always)]
    pub fn uart_wakeup_flag(&mut self) -> crate::BitWriter<'_, MEM_CTRL_SPEC> {
        <crate::BitWriter<'_, MEM_CTRL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 29 - enable uart wakeup not not"]
    #[inline(always)]
    pub fn uart_wakeup_en(&mut self) -> crate::BitWriter<'_, MEM_CTRL_SPEC> {
        <crate::BitWriter<'_, MEM_CTRL_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - force off uart memory"]
    #[inline(always)]
    pub fn uart_mem_force_pd(&mut self) -> crate::BitWriter<'_, MEM_CTRL_SPEC> {
        <crate::BitWriter<'_, MEM_CTRL_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - force on uart memory"]
    #[inline(always)]
    pub fn uart_mem_force_pu(&mut self) -> crate::BitWriter<'_, MEM_CTRL_SPEC> {
        <crate::BitWriter<'_, MEM_CTRL_SPEC>>::new(self, 31)
    }
}
#[doc = "`MEM_CTRL` register"]
pub struct MEM_CTRL_SPEC;
unsafe impl crate::RegisterSpec for MEM_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x8000_0000;
}
