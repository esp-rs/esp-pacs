#[doc = "Register `TX_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TX_CTRL` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Selects how TX counts trailing bits after input EOF. 0: count bits read from the DMA FIFO. 1: count bits written to the peripheral buffer.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EOF_MODE {
    #[doc = "0: Count trailing bits read from the DMA FIFO."]
    ReadFromFifo    = 0,
    #[doc = "1: Count trailing bits written to the peripheral buffer."]
    WrittenToBuffer = 1,
}
impl From<EOF_MODE> for bool {
    #[inline(always)]
    fn from(variant: EOF_MODE) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<EOF_MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> EOF_MODE {
        match self.bits {
            false => EOF_MODE::ReadFromFifo,
            true => EOF_MODE::WrittenToBuffer,
        }
    }
    #[doc = "Count trailing bits read from the DMA FIFO."]
    #[inline(always)]
    pub fn is_read_from_fifo(&self) -> bool {
        *self == EOF_MODE::ReadFromFifo
    }
    #[doc = "Count trailing bits written to the peripheral buffer."]
    #[inline(always)]
    pub fn is_written_to_buffer(&self) -> bool {
        *self == EOF_MODE::WrittenToBuffer
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, EOF_MODE>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Count trailing bits read from the DMA FIFO."]
    #[inline(always)]
    pub fn read_from_fifo(self) -> &'a mut REG::W {
        self.variant(EOF_MODE::ReadFromFifo)
    }
    #[doc = "Count trailing bits written to the peripheral buffer."]
    #[inline(always)]
    pub fn written_to_buffer(self) -> &'a mut REG::W {
        self.variant(EOF_MODE::WrittenToBuffer)
    }
}
#[doc = "write this bit to specify the LOOP instruction condition mode of bitscrambler tx core, 0: use the little than operator to get the condition, 1: use not equal operator to get the condition\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum COND_MODE {
    #[doc = "0: Condition is true when counter is less than threshold."]
    LessThan = 0,
    #[doc = "1: Condition is true when counter is not equal to threshold."]
    NotEqual = 1,
}
impl From<COND_MODE> for bool {
    #[inline(always)]
    fn from(variant: COND_MODE) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<COND_MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> COND_MODE {
        match self.bits {
            false => COND_MODE::LessThan,
            true => COND_MODE::NotEqual,
        }
    }
    #[doc = "Condition is true when counter is less than threshold."]
    #[inline(always)]
    pub fn is_less_than(&self) -> bool {
        *self == COND_MODE::LessThan
    }
    #[doc = "Condition is true when counter is not equal to threshold."]
    #[inline(always)]
    pub fn is_not_equal(&self) -> bool {
        *self == COND_MODE::NotEqual
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, COND_MODE>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Condition is true when counter is less than threshold."]
    #[inline(always)]
    pub fn less_than(self) -> &'a mut REG::W {
        self.variant(COND_MODE::LessThan)
    }
    #[doc = "Condition is true when counter is not equal to threshold."]
    #[inline(always)]
    pub fn not_equal(self) -> &'a mut REG::W {
        self.variant(COND_MODE::NotEqual)
    }
}
#[doc = "write this bit to set the bitscrambler tx core fetch instruction mode, 0: prefetch by reset, 1: fetch by instrutions\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FETCH_MODE {
    #[doc = "0: Prefetch data on reset."]
    PrefetchOnReset    = 0,
    #[doc = "1: Fetch data according to instructions."]
    FetchByInstruction = 1,
}
impl From<FETCH_MODE> for bool {
    #[inline(always)]
    fn from(variant: FETCH_MODE) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<FETCH_MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> FETCH_MODE {
        match self.bits {
            false => FETCH_MODE::PrefetchOnReset,
            true => FETCH_MODE::FetchByInstruction,
        }
    }
    #[doc = "Prefetch data on reset."]
    #[inline(always)]
    pub fn is_prefetch_on_reset(&self) -> bool {
        *self == FETCH_MODE::PrefetchOnReset
    }
    #[doc = "Fetch data according to instructions."]
    #[inline(always)]
    pub fn is_fetch_by_instruction(&self) -> bool {
        *self == FETCH_MODE::FetchByInstruction
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, FETCH_MODE>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Prefetch data on reset."]
    #[inline(always)]
    pub fn prefetch_on_reset(self) -> &'a mut REG::W {
        self.variant(FETCH_MODE::PrefetchOnReset)
    }
    #[doc = "Fetch data according to instructions."]
    #[inline(always)]
    pub fn fetch_by_instruction(self) -> &'a mut REG::W {
        self.variant(FETCH_MODE::FetchByInstruction)
    }
}
#[doc = "write this bit to set the bitscrambler tx core halt mode when tx_halt is set, 0: wait write data back done, , 1: ignore write data back\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HALT_MODE {
    #[doc = "0: Wait for remaining data to be written back before halting."]
    WaitWriteBack   = 0,
    #[doc = "1: Halt immediately without waiting for data write-back."]
    IgnoreWriteBack = 1,
}
impl From<HALT_MODE> for bool {
    #[inline(always)]
    fn from(variant: HALT_MODE) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<HALT_MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> HALT_MODE {
        match self.bits {
            false => HALT_MODE::WaitWriteBack,
            true => HALT_MODE::IgnoreWriteBack,
        }
    }
    #[doc = "Wait for remaining data to be written back before halting."]
    #[inline(always)]
    pub fn is_wait_write_back(&self) -> bool {
        *self == HALT_MODE::WaitWriteBack
    }
    #[doc = "Halt immediately without waiting for data write-back."]
    #[inline(always)]
    pub fn is_ignore_write_back(&self) -> bool {
        *self == HALT_MODE::IgnoreWriteBack
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, HALT_MODE>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Wait for remaining data to be written back before halting."]
    #[inline(always)]
    pub fn wait_write_back(self) -> &'a mut REG::W {
        self.variant(HALT_MODE::WaitWriteBack)
    }
    #[doc = "Halt immediately without waiting for data write-back."]
    #[inline(always)]
    pub fn ignore_write_back(self) -> &'a mut REG::W {
        self.variant(HALT_MODE::IgnoreWriteBack)
    }
}
#[doc = "write this bit to set the bitscrambler tx core read data mode when EOF received.0: wait read data, 1: ignore read data\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RD_DUMMY {
    #[doc = "0: Wait for valid input data on read."]
    WaitReadData   = 0,
    #[doc = "1: Ignore read data wait condition (dummy read)."]
    IgnoreReadData = 1,
}
impl From<RD_DUMMY> for bool {
    #[inline(always)]
    fn from(variant: RD_DUMMY) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<RD_DUMMY> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> RD_DUMMY {
        match self.bits {
            false => RD_DUMMY::WaitReadData,
            true => RD_DUMMY::IgnoreReadData,
        }
    }
    #[doc = "Wait for valid input data on read."]
    #[inline(always)]
    pub fn is_wait_read_data(&self) -> bool {
        *self == RD_DUMMY::WaitReadData
    }
    #[doc = "Ignore read data wait condition (dummy read)."]
    #[inline(always)]
    pub fn is_ignore_read_data(&self) -> bool {
        *self == RD_DUMMY::IgnoreReadData
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, RD_DUMMY>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Wait for valid input data on read."]
    #[inline(always)]
    pub fn wait_read_data(self) -> &'a mut REG::W {
        self.variant(RD_DUMMY::WaitReadData)
    }
    #[doc = "Ignore read data wait condition (dummy read)."]
    #[inline(always)]
    pub fn ignore_read_data(self) -> &'a mut REG::W {
        self.variant(RD_DUMMY::IgnoreReadData)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - write this bit to enable the bitscrambler tx"]
    #[inline(always)]
    pub fn tx_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - write this bit to pause the bitscrambler tx core"]
    #[inline(always)]
    pub fn tx_pause(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - write this bit to halt the bitscrambler tx core"]
    #[inline(always)]
    pub fn tx_halt(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Selects how TX counts trailing bits after input EOF. 0: count bits read from the DMA FIFO. 1: count bits written to the peripheral buffer."]
    #[inline(always)]
    pub fn tx_eof_mode(&self) -> crate::BitReader<EOF_MODE> {
        <crate::BitReader<EOF_MODE>>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - write this bit to specify the LOOP instruction condition mode of bitscrambler tx core, 0: use the little than operator to get the condition, 1: use not equal operator to get the condition"]
    #[inline(always)]
    pub fn tx_cond_mode(&self) -> crate::BitReader<COND_MODE> {
        <crate::BitReader<COND_MODE>>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - write this bit to set the bitscrambler tx core fetch instruction mode, 0: prefetch by reset, 1: fetch by instrutions"]
    #[inline(always)]
    pub fn tx_fetch_mode(&self) -> crate::BitReader<FETCH_MODE> {
        <crate::BitReader<FETCH_MODE>>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - write this bit to set the bitscrambler tx core halt mode when tx_halt is set, 0: wait write data back done, , 1: ignore write data back"]
    #[inline(always)]
    pub fn tx_halt_mode(&self) -> crate::BitReader<HALT_MODE> {
        <crate::BitReader<HALT_MODE>>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - write this bit to set the bitscrambler tx core read data mode when EOF received.0: wait read data, 1: ignore read data"]
    #[inline(always)]
    pub fn tx_rd_dummy(&self) -> crate::BitReader<RD_DUMMY> {
        <crate::BitReader<RD_DUMMY>>::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - write this bit to enable the bitscrambler tx"]
    #[inline(always)]
    pub fn tx_ena(&mut self) -> crate::BitWriter<'_, TX_CTRL_SPEC> {
        <crate::BitWriter<'_, TX_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - write this bit to pause the bitscrambler tx core"]
    #[inline(always)]
    pub fn tx_pause(&mut self) -> crate::BitWriter<'_, TX_CTRL_SPEC> {
        <crate::BitWriter<'_, TX_CTRL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - write this bit to halt the bitscrambler tx core"]
    #[inline(always)]
    pub fn tx_halt(&mut self) -> crate::BitWriter<'_, TX_CTRL_SPEC> {
        <crate::BitWriter<'_, TX_CTRL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Selects how TX counts trailing bits after input EOF. 0: count bits read from the DMA FIFO. 1: count bits written to the peripheral buffer."]
    #[inline(always)]
    pub fn tx_eof_mode(&mut self) -> crate::BitWriter<'_, TX_CTRL_SPEC, EOF_MODE> {
        <crate::BitWriter<'_, TX_CTRL_SPEC, EOF_MODE>>::new(self, 3)
    }
    #[doc = "Bit 4 - write this bit to specify the LOOP instruction condition mode of bitscrambler tx core, 0: use the little than operator to get the condition, 1: use not equal operator to get the condition"]
    #[inline(always)]
    pub fn tx_cond_mode(&mut self) -> crate::BitWriter<'_, TX_CTRL_SPEC, COND_MODE> {
        <crate::BitWriter<'_, TX_CTRL_SPEC, COND_MODE>>::new(self, 4)
    }
    #[doc = "Bit 5 - write this bit to set the bitscrambler tx core fetch instruction mode, 0: prefetch by reset, 1: fetch by instrutions"]
    #[inline(always)]
    pub fn tx_fetch_mode(&mut self) -> crate::BitWriter<'_, TX_CTRL_SPEC, FETCH_MODE> {
        <crate::BitWriter<'_, TX_CTRL_SPEC, FETCH_MODE>>::new(self, 5)
    }
    #[doc = "Bit 6 - write this bit to set the bitscrambler tx core halt mode when tx_halt is set, 0: wait write data back done, , 1: ignore write data back"]
    #[inline(always)]
    pub fn tx_halt_mode(&mut self) -> crate::BitWriter<'_, TX_CTRL_SPEC, HALT_MODE> {
        <crate::BitWriter<'_, TX_CTRL_SPEC, HALT_MODE>>::new(self, 6)
    }
    #[doc = "Bit 7 - write this bit to set the bitscrambler tx core read data mode when EOF received.0: wait read data, 1: ignore read data"]
    #[inline(always)]
    pub fn tx_rd_dummy(&mut self) -> crate::BitWriter<'_, TX_CTRL_SPEC, RD_DUMMY> {
        <crate::BitWriter<'_, TX_CTRL_SPEC, RD_DUMMY>>::new(self, 7)
    }
    #[doc = "Bit 8 - write this bit to reset the bitscrambler tx fifo"]
    #[inline(always)]
    pub fn tx_fifo_rst(&mut self) -> crate::BitWriter<'_, TX_CTRL_SPEC> {
        <crate::BitWriter<'_, TX_CTRL_SPEC>>::new(self, 8)
    }
}
#[doc = "`TX_CTRL` register"]
pub struct TX_CTRL_SPEC;
unsafe impl crate::RegisterSpec for TX_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x04;
}
