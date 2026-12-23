#[doc = "Register `OUT_CONF0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `OUT_CONF0` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Configures when to generate EOF flag.\\\\0: EOF flag for TX channel %s is generated when data to be transmitted has been pushed into FIFO in AHB_DMA.\\\\ 1: EOF flag for TX channel %s is generated when data to be transmitted has been popped from FIFO in AHB_DMA.\\\\\n\nValue on reset: 1"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OUT_EOF_MODE {
    #[doc = "0: Generate EOF flag when data is pushed into TX FIFO."]
    PushToFifo  = 0,
    #[doc = "1: Generate EOF flag when data is popped from TX FIFO."]
    PopFromFifo = 1,
}
impl From<OUT_EOF_MODE> for bool {
    #[inline(always)]
    fn from(variant: OUT_EOF_MODE) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<OUT_EOF_MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> OUT_EOF_MODE {
        match self.bits {
            false => OUT_EOF_MODE::PushToFifo,
            true => OUT_EOF_MODE::PopFromFifo,
        }
    }
    #[doc = "Generate EOF flag when data is pushed into TX FIFO."]
    #[inline(always)]
    pub fn is_push_to_fifo(&self) -> bool {
        *self == OUT_EOF_MODE::PushToFifo
    }
    #[doc = "Generate EOF flag when data is popped from TX FIFO."]
    #[inline(always)]
    pub fn is_pop_from_fifo(&self) -> bool {
        *self == OUT_EOF_MODE::PopFromFifo
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, OUT_EOF_MODE>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Generate EOF flag when data is pushed into TX FIFO."]
    #[inline(always)]
    pub fn push_to_fifo(self) -> &'a mut REG::W {
        self.variant(OUT_EOF_MODE::PushToFifo)
    }
    #[doc = "Generate EOF flag when data is popped from TX FIFO."]
    #[inline(always)]
    pub fn pop_from_fifo(self) -> &'a mut REG::W {
        self.variant(OUT_EOF_MODE::PopFromFifo)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Configures the reset state of AHB_DMA channel %s TX FSM and TX FIFO pointer.\\\\0: Release reset\\\\1: Reset\\\\"]
    #[inline(always)]
    pub fn out_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Reserved."]
    #[inline(always)]
    pub fn out_loop_test(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Configures whether or not to enable automatic outlink write-back when all the data in TX FIFO has been transmitted.\\\\0: Disable\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn out_auto_wrback(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Configures when to generate EOF flag.\\\\0: EOF flag for TX channel %s is generated when data to be transmitted has been pushed into FIFO in AHB_DMA.\\\\ 1: EOF flag for TX channel %s is generated when data to be transmitted has been popped from FIFO in AHB_DMA.\\\\"]
    #[inline(always)]
    pub fn out_eof_mode(&self) -> crate::BitReader<OUT_EOF_MODE> {
        <crate::BitReader<OUT_EOF_MODE>>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Configures whether or not to enable INCR burst transfer for TX channel %s reading descriptors.\\\\0: Disable\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn outdscr_burst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 6 - Configures whether or not to enable ETM control for TX channel %s.\\\\0: Disable\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn out_etm_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 8:9 - Configures max burst size for TX channel%s.\\\\2'b00: single\\\\ 2'b01: incr4\\\\ 2'b10: incr8\\\\ 2'b11: incr16\\\\"]
    #[inline(always)]
    pub fn out_data_burst_mode_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures the reset state of AHB_DMA channel %s TX FSM and TX FIFO pointer.\\\\0: Release reset\\\\1: Reset\\\\"]
    #[inline(always)]
    pub fn out_rst(&mut self) -> crate::BitWriter<'_, OUT_CONF0_SPEC> {
        <crate::BitWriter<'_, OUT_CONF0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Reserved."]
    #[inline(always)]
    pub fn out_loop_test(&mut self) -> crate::BitWriter<'_, OUT_CONF0_SPEC> {
        <crate::BitWriter<'_, OUT_CONF0_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Configures whether or not to enable automatic outlink write-back when all the data in TX FIFO has been transmitted.\\\\0: Disable\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn out_auto_wrback(&mut self) -> crate::BitWriter<'_, OUT_CONF0_SPEC> {
        <crate::BitWriter<'_, OUT_CONF0_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Configures when to generate EOF flag.\\\\0: EOF flag for TX channel %s is generated when data to be transmitted has been pushed into FIFO in AHB_DMA.\\\\ 1: EOF flag for TX channel %s is generated when data to be transmitted has been popped from FIFO in AHB_DMA.\\\\"]
    #[inline(always)]
    pub fn out_eof_mode(&mut self) -> crate::BitWriter<'_, OUT_CONF0_SPEC, OUT_EOF_MODE> {
        <crate::BitWriter<'_, OUT_CONF0_SPEC, OUT_EOF_MODE>>::new(self, 3)
    }
    #[doc = "Bit 4 - Configures whether or not to enable INCR burst transfer for TX channel %s reading descriptors.\\\\0: Disable\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn outdscr_burst_en(&mut self) -> crate::BitWriter<'_, OUT_CONF0_SPEC> {
        <crate::BitWriter<'_, OUT_CONF0_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 6 - Configures whether or not to enable ETM control for TX channel %s.\\\\0: Disable\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn out_etm_en(&mut self) -> crate::BitWriter<'_, OUT_CONF0_SPEC> {
        <crate::BitWriter<'_, OUT_CONF0_SPEC>>::new(self, 6)
    }
    #[doc = "Bits 8:9 - Configures max burst size for TX channel%s.\\\\2'b00: single\\\\ 2'b01: incr4\\\\ 2'b10: incr8\\\\ 2'b11: incr16\\\\"]
    #[inline(always)]
    pub fn out_data_burst_mode_sel(&mut self) -> crate::FieldWriter<'_, OUT_CONF0_SPEC, 2> {
        <crate::FieldWriter<'_, OUT_CONF0_SPEC, 2>>::new(self, 8)
    }
}
#[doc = "`OUT_CONF0` register"]
pub struct OUT_CONF0_SPEC;
unsafe impl crate::RegisterSpec for OUT_CONF0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x08;
}
