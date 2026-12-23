#[doc = "Register `AHB_DMA_OUT_CONF0_CH0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `AHB_DMA_OUT_CONF0_CH0` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Configures max burst size for TX channel0.\\\\2'b00: single\\\\ 2'b01: incr4\\\\ 2'b10: incr8\\\\ 2'b11: incr16\\\\\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum BURST_MODE {
    #[doc = "0: Single transfer."]
    Single = 0,
    #[doc = "1: INCR4 burst transfer."]
    Incr4  = 1,
    #[doc = "2: INCR8 burst transfer."]
    Incr8  = 2,
    #[doc = "3: INCR16 burst transfer."]
    Incr16 = 3,
}
impl From<BURST_MODE> for u8 {
    #[inline(always)]
    fn from(variant: BURST_MODE) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for BURST_MODE {
    type Ux = u8;
}
impl crate::IsEnum for BURST_MODE {}
impl crate::FieldReader<BURST_MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> BURST_MODE {
        match self.bits {
            0 => BURST_MODE::Single,
            1 => BURST_MODE::Incr4,
            2 => BURST_MODE::Incr8,
            3 => BURST_MODE::Incr16,
            _ => unreachable!(),
        }
    }
    #[doc = "Single transfer."]
    #[inline(always)]
    pub fn is_single(&self) -> bool {
        *self == BURST_MODE::Single
    }
    #[doc = "INCR4 burst transfer."]
    #[inline(always)]
    pub fn is_incr4(&self) -> bool {
        *self == BURST_MODE::Incr4
    }
    #[doc = "INCR8 burst transfer."]
    #[inline(always)]
    pub fn is_incr8(&self) -> bool {
        *self == BURST_MODE::Incr8
    }
    #[doc = "INCR16 burst transfer."]
    #[inline(always)]
    pub fn is_incr16(&self) -> bool {
        *self == BURST_MODE::Incr16
    }
}
impl<'a, REG> crate::FieldWriter<'a, REG, 2, BURST_MODE, crate::Safe>
where
    REG: crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Single transfer."]
    #[inline(always)]
    pub fn single(self) -> &'a mut REG::W {
        self.variant(BURST_MODE::Single)
    }
    #[doc = "INCR4 burst transfer."]
    #[inline(always)]
    pub fn incr4(self) -> &'a mut REG::W {
        self.variant(BURST_MODE::Incr4)
    }
    #[doc = "INCR8 burst transfer."]
    #[inline(always)]
    pub fn incr8(self) -> &'a mut REG::W {
        self.variant(BURST_MODE::Incr8)
    }
    #[doc = "INCR16 burst transfer."]
    #[inline(always)]
    pub fn incr16(self) -> &'a mut REG::W {
        self.variant(BURST_MODE::Incr16)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Configures the reset state of AHB_DMA channel 0 TX FSM and TX FIFO pointer.\\\\0: Release reset\\\\1: Reset\\\\"]
    #[inline(always)]
    pub fn ahb_dma_out_rst_ch0(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Reserved."]
    #[inline(always)]
    pub fn ahb_dma_out_loop_test_ch0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Configures whether to enable automatic outlink write-back when all the data in TX FIFO has been transmitted.\\\\0: Disable\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn ahb_dma_out_auto_wrback_ch0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Configures when to generate EOF flag.\\\\0: EOF flag for TX channel 0 is generated when data to be transmitted has been pushed into FIFO in AHB_DMA.\\\\ 1: EOF flag for TX channel 0 is generated when data to be transmitted has been popped from FIFO in AHB_DMA.\\\\"]
    #[inline(always)]
    pub fn ahb_dma_out_eof_mode_ch0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Configures whether to enable INCR burst transfer for TX channel 0 reading descriptors.\\\\0: Disable\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn ahb_dma_outdscr_burst_en_ch0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 6 - Configures whether to enable ETM control for TX channel 0.\\\\0: Disable\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn ahb_dma_out_etm_en_ch0(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 8:9 - Configures max burst size for TX channel0.\\\\2'b00: single\\\\ 2'b01: incr4\\\\ 2'b10: incr8\\\\ 2'b11: incr16\\\\"]
    #[inline(always)]
    pub fn ahb_dma_out_data_burst_mode_sel_ch0(&self) -> crate::FieldReader<BURST_MODE> {
        <crate::FieldReader<BURST_MODE>>::new(((self.bits >> 8) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures the reset state of AHB_DMA channel 0 TX FSM and TX FIFO pointer.\\\\0: Release reset\\\\1: Reset\\\\"]
    #[inline(always)]
    pub fn ahb_dma_out_rst_ch0(&mut self) -> crate::BitWriter<'_, AHB_DMA_OUT_CONF0_CH0_SPEC> {
        <crate::BitWriter<'_, AHB_DMA_OUT_CONF0_CH0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Reserved."]
    #[inline(always)]
    pub fn ahb_dma_out_loop_test_ch0(
        &mut self,
    ) -> crate::BitWriter<'_, AHB_DMA_OUT_CONF0_CH0_SPEC> {
        <crate::BitWriter<'_, AHB_DMA_OUT_CONF0_CH0_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Configures whether to enable automatic outlink write-back when all the data in TX FIFO has been transmitted.\\\\0: Disable\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn ahb_dma_out_auto_wrback_ch0(
        &mut self,
    ) -> crate::BitWriter<'_, AHB_DMA_OUT_CONF0_CH0_SPEC> {
        <crate::BitWriter<'_, AHB_DMA_OUT_CONF0_CH0_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Configures when to generate EOF flag.\\\\0: EOF flag for TX channel 0 is generated when data to be transmitted has been pushed into FIFO in AHB_DMA.\\\\ 1: EOF flag for TX channel 0 is generated when data to be transmitted has been popped from FIFO in AHB_DMA.\\\\"]
    #[inline(always)]
    pub fn ahb_dma_out_eof_mode_ch0(&mut self) -> crate::BitWriter<'_, AHB_DMA_OUT_CONF0_CH0_SPEC> {
        <crate::BitWriter<'_, AHB_DMA_OUT_CONF0_CH0_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Configures whether to enable INCR burst transfer for TX channel 0 reading descriptors.\\\\0: Disable\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn ahb_dma_outdscr_burst_en_ch0(
        &mut self,
    ) -> crate::BitWriter<'_, AHB_DMA_OUT_CONF0_CH0_SPEC> {
        <crate::BitWriter<'_, AHB_DMA_OUT_CONF0_CH0_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 6 - Configures whether to enable ETM control for TX channel 0.\\\\0: Disable\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn ahb_dma_out_etm_en_ch0(&mut self) -> crate::BitWriter<'_, AHB_DMA_OUT_CONF0_CH0_SPEC> {
        <crate::BitWriter<'_, AHB_DMA_OUT_CONF0_CH0_SPEC>>::new(self, 6)
    }
    #[doc = "Bits 8:9 - Configures max burst size for TX channel0.\\\\2'b00: single\\\\ 2'b01: incr4\\\\ 2'b10: incr8\\\\ 2'b11: incr16\\\\"]
    #[inline(always)]
    pub fn ahb_dma_out_data_burst_mode_sel_ch0(
        &mut self,
    ) -> crate::FieldWriter<'_, AHB_DMA_OUT_CONF0_CH0_SPEC, 2, BURST_MODE, crate::Safe> {
        <crate::FieldWriter<'_, AHB_DMA_OUT_CONF0_CH0_SPEC, 2, BURST_MODE, crate::Safe>>::new(
            self, 8,
        )
    }
}
#[doc = "`AHB_DMA_OUT_CONF0_CH0` register"]
pub struct AHB_DMA_OUT_CONF0_CH0_SPEC;
unsafe impl crate::RegisterSpec for AHB_DMA_OUT_CONF0_CH0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x08;
}
