#[doc = "Register `CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Out EOF flag generation mode of TX FIFO. 1: EOF flag of TX is generated when the last data with EOF would be transmitted has been popped from FIFO of Crypto DMA; 0: EOF flag is generated when the last data with EOF would be transmitted has been pushed into FIFO of Crypto DMA.\n\nValue on reset: 1"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OUT_EOF_MODE {
    #[doc = "0: EOF flag is generated when the last data with EOF would be transmitted has been pushed into FIFO of Crypto DMA"]
    OnPush = 0,
    #[doc = "1: EOF flag is generated when the last data with EOF would be transmitted has been popped from FIFO of Crypto DMA"]
    OnPop  = 1,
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
            false => OUT_EOF_MODE::OnPush,
            true => OUT_EOF_MODE::OnPop,
        }
    }
    #[doc = "EOF flag is generated when the last data with EOF would be transmitted has been pushed into FIFO of Crypto DMA"]
    #[inline(always)]
    pub fn is_on_push(&self) -> bool {
        *self == OUT_EOF_MODE::OnPush
    }
    #[doc = "EOF flag is generated when the last data with EOF would be transmitted has been popped from FIFO of Crypto DMA"]
    #[inline(always)]
    pub fn is_on_pop(&self) -> bool {
        *self == OUT_EOF_MODE::OnPop
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, OUT_EOF_MODE>
where
    REG: crate::RegisterSpec,
{
    #[doc = "EOF flag is generated when the last data with EOF would be transmitted has been pushed into FIFO of Crypto DMA"]
    #[inline(always)]
    pub fn on_push(self) -> &'a mut REG::W {
        self.variant(OUT_EOF_MODE::OnPush)
    }
    #[doc = "EOF flag is generated when the last data with EOF would be transmitted has been popped from FIFO of Crypto DMA"]
    #[inline(always)]
    pub fn on_pop(self) -> &'a mut REG::W {
        self.variant(OUT_EOF_MODE::OnPop)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - This bit is used to reset crypto DMA in FSM and RX FIFO pointer."]
    #[inline(always)]
    pub fn in_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - This bit is used to reset crypto DMA out FSM and TX FIFO pointer."]
    #[inline(always)]
    pub fn out_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - This bit is used to reset crypto DMA AHB master FIFO pointer."]
    #[inline(always)]
    pub fn ahbm_fifo_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Reset crypto DMA AHB master."]
    #[inline(always)]
    pub fn ahbm_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Reserved"]
    #[inline(always)]
    pub fn in_loop_test(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Reserved"]
    #[inline(always)]
    pub fn out_loop_test(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Set this bit to enable automatic outlink-writeback when all the data in TX Buffer has been transmitted."]
    #[inline(always)]
    pub fn out_auto_wrback(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Reserved"]
    #[inline(always)]
    pub fn out_no_restart_clr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Out EOF flag generation mode of TX FIFO. 1: EOF flag of TX is generated when the last data with EOF would be transmitted has been popped from FIFO of Crypto DMA; 0: EOF flag is generated when the last data with EOF would be transmitted has been pushed into FIFO of Crypto DMA."]
    #[inline(always)]
    pub fn out_eof_mode(&self) -> crate::BitReader<OUT_EOF_MODE> {
        <crate::BitReader<OUT_EOF_MODE>>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Set this bit to enable INCR burst transfer when TX FIFO reads descriptor from internal RAM."]
    #[inline(always)]
    pub fn outdscr_burst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Set this bit to enable INCR burst transfer when RX FIFO reads descriptor from internal RAM."]
    #[inline(always)]
    pub fn indscr_burst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Set this bit to enable INCR burst transfer when TX FIFO reads data from internal RAM."]
    #[inline(always)]
    pub fn out_data_burst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Set this bit to enable automatic transmitting data from memory to memory via DMA."]
    #[inline(always)]
    pub fn mem_trans_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - This bit is used to reset crypto DMA in FSM and RX FIFO pointer."]
    #[inline(always)]
    pub fn in_rst(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - This bit is used to reset crypto DMA out FSM and TX FIFO pointer."]
    #[inline(always)]
    pub fn out_rst(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - This bit is used to reset crypto DMA AHB master FIFO pointer."]
    #[inline(always)]
    pub fn ahbm_fifo_rst(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Reset crypto DMA AHB master."]
    #[inline(always)]
    pub fn ahbm_rst(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Reserved"]
    #[inline(always)]
    pub fn in_loop_test(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Reserved"]
    #[inline(always)]
    pub fn out_loop_test(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - Set this bit to enable automatic outlink-writeback when all the data in TX Buffer has been transmitted."]
    #[inline(always)]
    pub fn out_auto_wrback(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Reserved"]
    #[inline(always)]
    pub fn out_no_restart_clr(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Out EOF flag generation mode of TX FIFO. 1: EOF flag of TX is generated when the last data with EOF would be transmitted has been popped from FIFO of Crypto DMA; 0: EOF flag is generated when the last data with EOF would be transmitted has been pushed into FIFO of Crypto DMA."]
    #[inline(always)]
    pub fn out_eof_mode(&mut self) -> crate::BitWriter<'_, CONF_SPEC, OUT_EOF_MODE> {
        <crate::BitWriter<'_, CONF_SPEC, OUT_EOF_MODE>>::new(self, 8)
    }
    #[doc = "Bit 9 - Set this bit to enable INCR burst transfer when TX FIFO reads descriptor from internal RAM."]
    #[inline(always)]
    pub fn outdscr_burst_en(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - Set this bit to enable INCR burst transfer when RX FIFO reads descriptor from internal RAM."]
    #[inline(always)]
    pub fn indscr_burst_en(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - Set this bit to enable INCR burst transfer when TX FIFO reads data from internal RAM."]
    #[inline(always)]
    pub fn out_data_burst_en(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - Set this bit to enable automatic transmitting data from memory to memory via DMA."]
    #[inline(always)]
    pub fn mem_trans_en(&mut self) -> crate::BitWriter<'_, CONF_SPEC> {
        <crate::BitWriter<'_, CONF_SPEC>>::new(self, 12)
    }
}
#[doc = "`CONF` register"]
pub struct CONF_SPEC;
unsafe impl crate::RegisterSpec for CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0100;
}
