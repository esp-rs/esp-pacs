#[doc = "Register `TRIGGER` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TRIGGER` writer"]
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
    #[doc = "Bit 2 - if this reg is 1, trace will loop wrtie trace_mem. If is 0, when mem_current_addr at mem_end_addr, it will stop at the mem_end_addr"]
    #[inline(always)]
    pub fn mem_loop(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - enable encoder auto-restart, when lost package, the encoder will end, if enable auto-restart, when fifo empty, encoder will restart and send a sync package."]
    #[inline(always)]
    pub fn restart_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - 0\\] set 1 start trace."]
    #[inline(always)]
    pub fn on(&mut self) -> crate::BitWriter<'_, TRIGGER_SPEC> {
        <crate::BitWriter<'_, TRIGGER_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - set 1 stop trace."]
    #[inline(always)]
    pub fn off(&mut self) -> crate::BitWriter<'_, TRIGGER_SPEC> {
        <crate::BitWriter<'_, TRIGGER_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - if this reg is 1, trace will loop wrtie trace_mem. If is 0, when mem_current_addr at mem_end_addr, it will stop at the mem_end_addr"]
    #[inline(always)]
    pub fn mem_loop(&mut self) -> crate::BitWriter<'_, TRIGGER_SPEC> {
        <crate::BitWriter<'_, TRIGGER_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - enable encoder auto-restart, when lost package, the encoder will end, if enable auto-restart, when fifo empty, encoder will restart and send a sync package."]
    #[inline(always)]
    pub fn restart_ena(&mut self) -> crate::BitWriter<'_, TRIGGER_SPEC> {
        <crate::BitWriter<'_, TRIGGER_SPEC>>::new(self, 3)
    }
}
#[doc = "`TRIGGER` register"]
pub struct TRIGGER_SPEC;
unsafe impl crate::RegisterSpec for TRIGGER_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0c;
}
