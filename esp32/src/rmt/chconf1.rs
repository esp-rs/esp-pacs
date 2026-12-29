#[doc = "Register `CH%sCONF1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CH%sCONF1` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "This is the mark of channel0's ram usage right.1'b1：receiver uses the ram 0：transmitter uses the ram\n\nValue on reset: 1"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MEM_OWNER {
    #[doc = "0: Transmitter owns RAM (software write)."]
    Tx = 0,
    #[doc = "1: Receiver owns RAM (hardware write)."]
    Rx = 1,
}
impl From<MEM_OWNER> for bool {
    #[inline(always)]
    fn from(variant: MEM_OWNER) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<MEM_OWNER> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> MEM_OWNER {
        match self.bits {
            false => MEM_OWNER::Tx,
            true => MEM_OWNER::Rx,
        }
    }
    #[doc = "Transmitter owns RAM (software write)."]
    #[inline(always)]
    pub fn is_tx(&self) -> bool {
        *self == MEM_OWNER::Tx
    }
    #[doc = "Receiver owns RAM (hardware write)."]
    #[inline(always)]
    pub fn is_rx(&self) -> bool {
        *self == MEM_OWNER::Rx
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, MEM_OWNER>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Transmitter owns RAM (software write)."]
    #[inline(always)]
    pub fn tx(self) -> &'a mut REG::W {
        self.variant(MEM_OWNER::Tx)
    }
    #[doc = "Receiver owns RAM (hardware write)."]
    #[inline(always)]
    pub fn rx(self) -> &'a mut REG::W {
        self.variant(MEM_OWNER::Rx)
    }
}
#[doc = "This bit is used to select base clock. 1'b1:clk_apb 1'b0:clk_ref\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum REF_ALWAYS_ON {
    #[doc = "0: REF_TICK."]
    RefTick = 0,
    #[doc = "1: APB_CLK."]
    Apb     = 1,
}
impl From<REF_ALWAYS_ON> for bool {
    #[inline(always)]
    fn from(variant: REF_ALWAYS_ON) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<REF_ALWAYS_ON> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> REF_ALWAYS_ON {
        match self.bits {
            false => REF_ALWAYS_ON::RefTick,
            true => REF_ALWAYS_ON::Apb,
        }
    }
    #[doc = "REF_TICK."]
    #[inline(always)]
    pub fn is_ref_tick(&self) -> bool {
        *self == REF_ALWAYS_ON::RefTick
    }
    #[doc = "APB_CLK."]
    #[inline(always)]
    pub fn is_apb(&self) -> bool {
        *self == REF_ALWAYS_ON::Apb
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, REF_ALWAYS_ON>
where
    REG: crate::RegisterSpec,
{
    #[doc = "REF_TICK."]
    #[inline(always)]
    pub fn ref_tick(self) -> &'a mut REG::W {
        self.variant(REF_ALWAYS_ON::RefTick)
    }
    #[doc = "APB_CLK."]
    #[inline(always)]
    pub fn apb(self) -> &'a mut REG::W {
        self.variant(REF_ALWAYS_ON::Apb)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Set this bit to start sending data for channel0."]
    #[inline(always)]
    pub fn tx_start(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Set this bit to enbale receving data for channel0."]
    #[inline(always)]
    pub fn rx_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Set this bit to reset write ram address for channel0 by receiver access."]
    #[inline(always)]
    pub fn mem_wr_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Set this bit to reset read ram address for channel0 by transmitter access."]
    #[inline(always)]
    pub fn mem_rd_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Set this bit to reset W/R ram address for channel0 by apb fifo access"]
    #[inline(always)]
    pub fn apb_mem_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - This is the mark of channel0's ram usage right.1'b1：receiver uses the ram 0：transmitter uses the ram"]
    #[inline(always)]
    pub fn mem_owner(&self) -> crate::BitReader<MEM_OWNER> {
        <crate::BitReader<MEM_OWNER>>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Set this bit to continue sending from the first data to the last data in channel0 again and again."]
    #[inline(always)]
    pub fn tx_conti_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - This is the receive filter enable bit for channel0."]
    #[inline(always)]
    pub fn rx_filter_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:15 - in receive mode channel0 ignore input pulse when the pulse width is smaller then this value."]
    #[inline(always)]
    pub fn rx_filter_thres(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bit 16 - This bit is used to reset divider in channel0."]
    #[inline(always)]
    pub fn ref_cnt_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - This bit is used to select base clock. 1'b1:clk_apb 1'b0:clk_ref"]
    #[inline(always)]
    pub fn ref_always_on(&self) -> crate::BitReader<REF_ALWAYS_ON> {
        <crate::BitReader<REF_ALWAYS_ON>>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - This bit configures the output signal's level for channel0 in IDLE state."]
    #[inline(always)]
    pub fn idle_out_lv(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - This is the output enable control bit for channel0 in IDLE state."]
    #[inline(always)]
    pub fn idle_out_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Set this bit to start sending data for channel0."]
    #[inline(always)]
    pub fn tx_start(&mut self) -> crate::BitWriter<'_, CHCONF1_SPEC> {
        <crate::BitWriter<'_, CHCONF1_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set this bit to enbale receving data for channel0."]
    #[inline(always)]
    pub fn rx_en(&mut self) -> crate::BitWriter<'_, CHCONF1_SPEC> {
        <crate::BitWriter<'_, CHCONF1_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Set this bit to reset write ram address for channel0 by receiver access."]
    #[inline(always)]
    pub fn mem_wr_rst(&mut self) -> crate::BitWriter<'_, CHCONF1_SPEC> {
        <crate::BitWriter<'_, CHCONF1_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Set this bit to reset read ram address for channel0 by transmitter access."]
    #[inline(always)]
    pub fn mem_rd_rst(&mut self) -> crate::BitWriter<'_, CHCONF1_SPEC> {
        <crate::BitWriter<'_, CHCONF1_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Set this bit to reset W/R ram address for channel0 by apb fifo access"]
    #[inline(always)]
    pub fn apb_mem_rst(&mut self) -> crate::BitWriter<'_, CHCONF1_SPEC> {
        <crate::BitWriter<'_, CHCONF1_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - This is the mark of channel0's ram usage right.1'b1：receiver uses the ram 0：transmitter uses the ram"]
    #[inline(always)]
    pub fn mem_owner(&mut self) -> crate::BitWriter<'_, CHCONF1_SPEC, MEM_OWNER> {
        <crate::BitWriter<'_, CHCONF1_SPEC, MEM_OWNER>>::new(self, 5)
    }
    #[doc = "Bit 6 - Set this bit to continue sending from the first data to the last data in channel0 again and again."]
    #[inline(always)]
    pub fn tx_conti_mode(&mut self) -> crate::BitWriter<'_, CHCONF1_SPEC> {
        <crate::BitWriter<'_, CHCONF1_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - This is the receive filter enable bit for channel0."]
    #[inline(always)]
    pub fn rx_filter_en(&mut self) -> crate::BitWriter<'_, CHCONF1_SPEC> {
        <crate::BitWriter<'_, CHCONF1_SPEC>>::new(self, 7)
    }
    #[doc = "Bits 8:15 - in receive mode channel0 ignore input pulse when the pulse width is smaller then this value."]
    #[inline(always)]
    pub fn rx_filter_thres(&mut self) -> crate::FieldWriter<'_, CHCONF1_SPEC, 8> {
        <crate::FieldWriter<'_, CHCONF1_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bit 16 - This bit is used to reset divider in channel0."]
    #[inline(always)]
    pub fn ref_cnt_rst(&mut self) -> crate::BitWriter<'_, CHCONF1_SPEC> {
        <crate::BitWriter<'_, CHCONF1_SPEC>>::new(self, 16)
    }
    #[doc = "Bit 17 - This bit is used to select base clock. 1'b1:clk_apb 1'b0:clk_ref"]
    #[inline(always)]
    pub fn ref_always_on(&mut self) -> crate::BitWriter<'_, CHCONF1_SPEC, REF_ALWAYS_ON> {
        <crate::BitWriter<'_, CHCONF1_SPEC, REF_ALWAYS_ON>>::new(self, 17)
    }
    #[doc = "Bit 18 - This bit configures the output signal's level for channel0 in IDLE state."]
    #[inline(always)]
    pub fn idle_out_lv(&mut self) -> crate::BitWriter<'_, CHCONF1_SPEC> {
        <crate::BitWriter<'_, CHCONF1_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 19 - This is the output enable control bit for channel0 in IDLE state."]
    #[inline(always)]
    pub fn idle_out_en(&mut self) -> crate::BitWriter<'_, CHCONF1_SPEC> {
        <crate::BitWriter<'_, CHCONF1_SPEC>>::new(self, 19)
    }
}
#[doc = "`CH%sCONF1` register"]
pub struct CHCONF1_SPEC;
unsafe impl crate::RegisterSpec for CHCONF1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0f20;
}
