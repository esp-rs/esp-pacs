#[doc = "Register `IN_CONF0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `IN_CONF0` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Configures max burst size for Rx channel%s.\\\\2'b00: single\\\\ 2'b01: incr4\\\\ 2'b10: incr8\\\\ 2'b11: incr16\\\\\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum BURST_MODE {
    #[doc = "0: Single transfer (no burst)."]
    Single = 0,
    #[doc = "1: INCR4 burst transfer (16 bytes)."]
    Incr4  = 1,
    #[doc = "2: INCR8 burst transfer (32 bytes)."]
    Incr8  = 2,
    #[doc = "3: INCR16 burst transfer (64 bytes)."]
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
    #[doc = "Single transfer (no burst)."]
    #[inline(always)]
    pub fn is_single(&self) -> bool {
        *self == BURST_MODE::Single
    }
    #[doc = "INCR4 burst transfer (16 bytes)."]
    #[inline(always)]
    pub fn is_incr4(&self) -> bool {
        *self == BURST_MODE::Incr4
    }
    #[doc = "INCR8 burst transfer (32 bytes)."]
    #[inline(always)]
    pub fn is_incr8(&self) -> bool {
        *self == BURST_MODE::Incr8
    }
    #[doc = "INCR16 burst transfer (64 bytes)."]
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
    #[doc = "Single transfer (no burst)."]
    #[inline(always)]
    pub fn single(self) -> &'a mut REG::W {
        self.variant(BURST_MODE::Single)
    }
    #[doc = "INCR4 burst transfer (16 bytes)."]
    #[inline(always)]
    pub fn incr4(self) -> &'a mut REG::W {
        self.variant(BURST_MODE::Incr4)
    }
    #[doc = "INCR8 burst transfer (32 bytes)."]
    #[inline(always)]
    pub fn incr8(self) -> &'a mut REG::W {
        self.variant(BURST_MODE::Incr8)
    }
    #[doc = "INCR16 burst transfer (64 bytes)."]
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
    #[doc = "Bit 0 - Write 1 and then 0 to reset AHB_DMA channel 0 RX FSM and RX FIFO pointer."]
    #[inline(always)]
    pub fn in_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Reserved."]
    #[inline(always)]
    pub fn in_loop_test(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Configures whether or not to enable INCR burst transfer for RX channel %s to read descriptors.\\\\0: Disable\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn indscr_burst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 4 - Configures whether or not to enable memory-to-memory data transfer.\\\\0: Disable\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn mem_trans_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Configures whether or not to enable ETM control for RX channel%s.\\\\0: Disable\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn in_etm_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bits 6:7 - Configures max burst size for Rx channel%s.\\\\2'b00: single\\\\ 2'b01: incr4\\\\ 2'b10: incr8\\\\ 2'b11: incr16\\\\"]
    #[inline(always)]
    pub fn in_data_burst_mode_sel(&self) -> crate::FieldReader<BURST_MODE> {
        <crate::FieldReader<BURST_MODE>>::new(((self.bits >> 6) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Write 1 and then 0 to reset AHB_DMA channel 0 RX FSM and RX FIFO pointer."]
    #[inline(always)]
    pub fn in_rst(&mut self) -> crate::BitWriter<'_, IN_CONF0_SPEC> {
        <crate::BitWriter<'_, IN_CONF0_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Reserved."]
    #[inline(always)]
    pub fn in_loop_test(&mut self) -> crate::BitWriter<'_, IN_CONF0_SPEC> {
        <crate::BitWriter<'_, IN_CONF0_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Configures whether or not to enable INCR burst transfer for RX channel %s to read descriptors.\\\\0: Disable\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn indscr_burst_en(&mut self) -> crate::BitWriter<'_, IN_CONF0_SPEC> {
        <crate::BitWriter<'_, IN_CONF0_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 4 - Configures whether or not to enable memory-to-memory data transfer.\\\\0: Disable\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn mem_trans_en(&mut self) -> crate::BitWriter<'_, IN_CONF0_SPEC> {
        <crate::BitWriter<'_, IN_CONF0_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Configures whether or not to enable ETM control for RX channel%s.\\\\0: Disable\\\\1: Enable\\\\"]
    #[inline(always)]
    pub fn in_etm_en(&mut self) -> crate::BitWriter<'_, IN_CONF0_SPEC> {
        <crate::BitWriter<'_, IN_CONF0_SPEC>>::new(self, 5)
    }
    #[doc = "Bits 6:7 - Configures max burst size for Rx channel%s.\\\\2'b00: single\\\\ 2'b01: incr4\\\\ 2'b10: incr8\\\\ 2'b11: incr16\\\\"]
    #[inline(always)]
    pub fn in_data_burst_mode_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, IN_CONF0_SPEC, 2, BURST_MODE, crate::Safe> {
        <crate::FieldWriter<'_, IN_CONF0_SPEC, 2, BURST_MODE, crate::Safe>>::new(self, 6)
    }
}
#[doc = "`IN_CONF0` register"]
pub struct IN_CONF0_SPEC;
unsafe impl crate::RegisterSpec for IN_CONF0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
