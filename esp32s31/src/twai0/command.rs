#[doc = "Register `COMMAND` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 1 - RX Buffer read pointer move."]
    #[inline(always)]
    pub fn rxrpmv(&mut self) -> crate::BitWriter<'_, COMMAND_SPEC> {
        <crate::BitWriter<'_, COMMAND_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Release RX Buffer. This command flushes RX buffer and resets its memory pointers. 0: invalid 1: delete"]
    #[inline(always)]
    pub fn rrb(&mut self) -> crate::BitWriter<'_, COMMAND_SPEC> {
        <crate::BitWriter<'_, COMMAND_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Clear Data Overrun flag in RX buffer. 0: invalid 1: clear"]
    #[inline(always)]
    pub fn cdo(&mut self) -> crate::BitWriter<'_, COMMAND_SPEC> {
        <crate::BitWriter<'_, COMMAND_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Error Counters Reset. When unit is bus off, issuing this command will request erasing TEC, REC counters after 128 consecutive ocurrences of 11 recessive bits. Upon completion, TEC and REC are erased and fault confinement State is set to error-active. When unit is not bus-off, or when unit is bus-off due to being disabled (SETTINGS\\[ENA\\] = ’0’), this command has no effect."]
    #[inline(always)]
    pub fn ercrst(&mut self) -> crate::BitWriter<'_, COMMAND_SPEC> {
        <crate::BitWriter<'_, COMMAND_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Clear RX bus traffic counter (RX_COUNTER register)."]
    #[inline(always)]
    pub fn rxfcrst(&mut self) -> crate::BitWriter<'_, COMMAND_SPEC> {
        <crate::BitWriter<'_, COMMAND_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Clear TX bus traffic counter (TX_COUNTER register)."]
    #[inline(always)]
    pub fn txfcrst(&mut self) -> crate::BitWriter<'_, COMMAND_SPEC> {
        <crate::BitWriter<'_, COMMAND_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Clear Protocol exception status (STATUS\\[PEXS\\])."]
    #[inline(always)]
    pub fn cpexs(&mut self) -> crate::BitWriter<'_, COMMAND_SPEC> {
        <crate::BitWriter<'_, COMMAND_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Clear STATUS\\[RXPE\\] flag."]
    #[inline(always)]
    pub fn crxpe(&mut self) -> crate::BitWriter<'_, COMMAND_SPEC> {
        <crate::BitWriter<'_, COMMAND_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - Clear STATUS\\[TXPE\\] flag."]
    #[inline(always)]
    pub fn ctxpe(&mut self) -> crate::BitWriter<'_, COMMAND_SPEC> {
        <crate::BitWriter<'_, COMMAND_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Clear STATUS\\[TXDPE\\] flag."]
    #[inline(always)]
    pub fn ctxdpe(&mut self) -> crate::BitWriter<'_, COMMAND_SPEC> {
        <crate::BitWriter<'_, COMMAND_SPEC>>::new(self, 10)
    }
}
#[doc = "`COMMAND` register"]
pub struct COMMAND_SPEC;
unsafe impl crate::RegisterSpec for COMMAND_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
