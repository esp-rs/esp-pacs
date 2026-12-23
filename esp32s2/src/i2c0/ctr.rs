#[doc = "Register `CTR` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CTR` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "0: direct output. 1: open drain output.\n\nValue on reset: 1"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SDA_FORCE_OUT {
    #[doc = "0: Open-drain output."]
    OpenDrain    = 0,
    #[doc = "1: Direct output."]
    DirectOutput = 1,
}
impl From<SDA_FORCE_OUT> for bool {
    #[inline(always)]
    fn from(variant: SDA_FORCE_OUT) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<SDA_FORCE_OUT> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> SDA_FORCE_OUT {
        match self.bits {
            false => SDA_FORCE_OUT::OpenDrain,
            true => SDA_FORCE_OUT::DirectOutput,
        }
    }
    #[doc = "Open-drain output."]
    #[inline(always)]
    pub fn is_open_drain(&self) -> bool {
        *self == SDA_FORCE_OUT::OpenDrain
    }
    #[doc = "Direct output."]
    #[inline(always)]
    pub fn is_direct_output(&self) -> bool {
        *self == SDA_FORCE_OUT::DirectOutput
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, SDA_FORCE_OUT>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Open-drain output."]
    #[inline(always)]
    pub fn open_drain(self) -> &'a mut REG::W {
        self.variant(SDA_FORCE_OUT::OpenDrain)
    }
    #[doc = "Direct output."]
    #[inline(always)]
    pub fn direct_output(self) -> &'a mut REG::W {
        self.variant(SDA_FORCE_OUT::DirectOutput)
    }
}
#[doc = "0: direct output. 1: open drain output.\n\nValue on reset: 1"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SCL_FORCE_OUT {
    #[doc = "0: Open-drain output."]
    OpenDrain    = 0,
    #[doc = "1: Direct output."]
    DirectOutput = 1,
}
impl From<SCL_FORCE_OUT> for bool {
    #[inline(always)]
    fn from(variant: SCL_FORCE_OUT) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<SCL_FORCE_OUT> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> SCL_FORCE_OUT {
        match self.bits {
            false => SCL_FORCE_OUT::OpenDrain,
            true => SCL_FORCE_OUT::DirectOutput,
        }
    }
    #[doc = "Open-drain output."]
    #[inline(always)]
    pub fn is_open_drain(&self) -> bool {
        *self == SCL_FORCE_OUT::OpenDrain
    }
    #[doc = "Direct output."]
    #[inline(always)]
    pub fn is_direct_output(&self) -> bool {
        *self == SCL_FORCE_OUT::DirectOutput
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, SCL_FORCE_OUT>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Open-drain output."]
    #[inline(always)]
    pub fn open_drain(self) -> &'a mut REG::W {
        self.variant(SCL_FORCE_OUT::OpenDrain)
    }
    #[doc = "Direct output."]
    #[inline(always)]
    pub fn direct_output(self) -> &'a mut REG::W {
        self.variant(SCL_FORCE_OUT::DirectOutput)
    }
}
#[doc = "This register is used to select the sample mode. 1: sample SDA data on the SCL low level. 0: sample SDA data on the SCL high level.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SAMPLE_SCL_LEVEL {
    #[doc = "0: Sample SDA data on SCL high level."]
    High = 0,
    #[doc = "1: Sample SDA data on SCL low level."]
    Low  = 1,
}
impl From<SAMPLE_SCL_LEVEL> for bool {
    #[inline(always)]
    fn from(variant: SAMPLE_SCL_LEVEL) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<SAMPLE_SCL_LEVEL> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> SAMPLE_SCL_LEVEL {
        match self.bits {
            false => SAMPLE_SCL_LEVEL::High,
            true => SAMPLE_SCL_LEVEL::Low,
        }
    }
    #[doc = "Sample SDA data on SCL high level."]
    #[inline(always)]
    pub fn is_high(&self) -> bool {
        *self == SAMPLE_SCL_LEVEL::High
    }
    #[doc = "Sample SDA data on SCL low level."]
    #[inline(always)]
    pub fn is_low(&self) -> bool {
        *self == SAMPLE_SCL_LEVEL::Low
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, SAMPLE_SCL_LEVEL>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Sample SDA data on SCL high level."]
    #[inline(always)]
    pub fn high(self) -> &'a mut REG::W {
        self.variant(SAMPLE_SCL_LEVEL::High)
    }
    #[doc = "Sample SDA data on SCL low level."]
    #[inline(always)]
    pub fn low(self) -> &'a mut REG::W {
        self.variant(SAMPLE_SCL_LEVEL::Low)
    }
}
#[doc = "Set this bit to configure the module as an I2C Master. Clear this bit to configure the module as an I2C Slave.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MS_MODE {
    #[doc = "0: I2C slave mode."]
    Slave  = 0,
    #[doc = "1: I2C master mode."]
    Master = 1,
}
impl From<MS_MODE> for bool {
    #[inline(always)]
    fn from(variant: MS_MODE) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<MS_MODE> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> MS_MODE {
        match self.bits {
            false => MS_MODE::Slave,
            true => MS_MODE::Master,
        }
    }
    #[doc = "I2C slave mode."]
    #[inline(always)]
    pub fn is_slave(&self) -> bool {
        *self == MS_MODE::Slave
    }
    #[doc = "I2C master mode."]
    #[inline(always)]
    pub fn is_master(&self) -> bool {
        *self == MS_MODE::Master
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, MS_MODE>
where
    REG: crate::RegisterSpec,
{
    #[doc = "I2C slave mode."]
    #[inline(always)]
    pub fn slave(self) -> &'a mut REG::W {
        self.variant(MS_MODE::Slave)
    }
    #[doc = "I2C master mode."]
    #[inline(always)]
    pub fn master(self) -> &'a mut REG::W {
        self.variant(MS_MODE::Master)
    }
}
#[doc = "This bit is used to control the sending mode for data needing to be sent. 1: send data from the least significant bit. 0: send data from the most significant bit.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BIT_ORDER {
    #[doc = "0: MSB first."]
    MsbFirst = 0,
    #[doc = "1: LSB first."]
    LsbFirst = 1,
}
impl From<BIT_ORDER> for bool {
    #[inline(always)]
    fn from(variant: BIT_ORDER) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<BIT_ORDER> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> BIT_ORDER {
        match self.bits {
            false => BIT_ORDER::MsbFirst,
            true => BIT_ORDER::LsbFirst,
        }
    }
    #[doc = "MSB first."]
    #[inline(always)]
    pub fn is_msb_first(&self) -> bool {
        *self == BIT_ORDER::MsbFirst
    }
    #[doc = "LSB first."]
    #[inline(always)]
    pub fn is_lsb_first(&self) -> bool {
        *self == BIT_ORDER::LsbFirst
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, BIT_ORDER>
where
    REG: crate::RegisterSpec,
{
    #[doc = "MSB first."]
    #[inline(always)]
    pub fn msb_first(self) -> &'a mut REG::W {
        self.variant(BIT_ORDER::MsbFirst)
    }
    #[doc = "LSB first."]
    #[inline(always)]
    pub fn lsb_first(self) -> &'a mut REG::W {
        self.variant(BIT_ORDER::LsbFirst)
    }
}
#[doc = "This register is used to control the REF_TICK.\n\nValue on reset: 1"]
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
    #[doc = "Bit 0 - 0: direct output. 1: open drain output."]
    #[inline(always)]
    pub fn sda_force_out(&self) -> crate::BitReader<SDA_FORCE_OUT> {
        <crate::BitReader<SDA_FORCE_OUT>>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - 0: direct output. 1: open drain output."]
    #[inline(always)]
    pub fn scl_force_out(&self) -> crate::BitReader<SCL_FORCE_OUT> {
        <crate::BitReader<SCL_FORCE_OUT>>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - This register is used to select the sample mode. 1: sample SDA data on the SCL low level. 0: sample SDA data on the SCL high level."]
    #[inline(always)]
    pub fn sample_scl_level(&self) -> crate::BitReader<SAMPLE_SCL_LEVEL> {
        <crate::BitReader<SAMPLE_SCL_LEVEL>>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - This register is used to configure the ACK value that need to sent by master when the rx_fifo_cnt has reached the threshold."]
    #[inline(always)]
    pub fn rx_full_ack_level(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Set this bit to configure the module as an I2C Master. Clear this bit to configure the module as an I2C Slave."]
    #[inline(always)]
    pub fn ms_mode(&self) -> crate::BitReader<MS_MODE> {
        <crate::BitReader<MS_MODE>>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Set this bit to start sending the data in TX FIFO."]
    #[inline(always)]
    pub fn trans_start(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - This bit is used to control the sending mode for data needing to be sent. 1: send data from the least significant bit. 0: send data from the most significant bit."]
    #[inline(always)]
    pub fn tx_lsb_first(&self) -> crate::BitReader<BIT_ORDER> {
        <crate::BitReader<BIT_ORDER>>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - This bit is used to control the storage mode for received data. 1: receive data from the least significant bit. 0: receive data from the most significant bit."]
    #[inline(always)]
    pub fn rx_lsb_first(&self) -> crate::BitReader<BIT_ORDER> {
        <crate::BitReader<BIT_ORDER>>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Reserved."]
    #[inline(always)]
    pub fn clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - This is the enable bit for I2C bus arbitration function."]
    #[inline(always)]
    pub fn arbitration_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - This register is used to reset the SCL_FSM."]
    #[inline(always)]
    pub fn fsm_rst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - This register is used to control the REF_TICK."]
    #[inline(always)]
    pub fn ref_always_on(&self) -> crate::BitReader<REF_ALWAYS_ON> {
        <crate::BitReader<REF_ALWAYS_ON>>::new(((self.bits >> 11) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - 0: direct output. 1: open drain output."]
    #[inline(always)]
    pub fn sda_force_out(&mut self) -> crate::BitWriter<'_, CTR_SPEC, SDA_FORCE_OUT> {
        <crate::BitWriter<'_, CTR_SPEC, SDA_FORCE_OUT>>::new(self, 0)
    }
    #[doc = "Bit 1 - 0: direct output. 1: open drain output."]
    #[inline(always)]
    pub fn scl_force_out(&mut self) -> crate::BitWriter<'_, CTR_SPEC, SCL_FORCE_OUT> {
        <crate::BitWriter<'_, CTR_SPEC, SCL_FORCE_OUT>>::new(self, 1)
    }
    #[doc = "Bit 2 - This register is used to select the sample mode. 1: sample SDA data on the SCL low level. 0: sample SDA data on the SCL high level."]
    #[inline(always)]
    pub fn sample_scl_level(&mut self) -> crate::BitWriter<'_, CTR_SPEC, SAMPLE_SCL_LEVEL> {
        <crate::BitWriter<'_, CTR_SPEC, SAMPLE_SCL_LEVEL>>::new(self, 2)
    }
    #[doc = "Bit 3 - This register is used to configure the ACK value that need to sent by master when the rx_fifo_cnt has reached the threshold."]
    #[inline(always)]
    pub fn rx_full_ack_level(&mut self) -> crate::BitWriter<'_, CTR_SPEC> {
        <crate::BitWriter<'_, CTR_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - Set this bit to configure the module as an I2C Master. Clear this bit to configure the module as an I2C Slave."]
    #[inline(always)]
    pub fn ms_mode(&mut self) -> crate::BitWriter<'_, CTR_SPEC, MS_MODE> {
        <crate::BitWriter<'_, CTR_SPEC, MS_MODE>>::new(self, 4)
    }
    #[doc = "Bit 5 - Set this bit to start sending the data in TX FIFO."]
    #[inline(always)]
    pub fn trans_start(&mut self) -> crate::BitWriter<'_, CTR_SPEC> {
        <crate::BitWriter<'_, CTR_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - This bit is used to control the sending mode for data needing to be sent. 1: send data from the least significant bit. 0: send data from the most significant bit."]
    #[inline(always)]
    pub fn tx_lsb_first(&mut self) -> crate::BitWriter<'_, CTR_SPEC, BIT_ORDER> {
        <crate::BitWriter<'_, CTR_SPEC, BIT_ORDER>>::new(self, 6)
    }
    #[doc = "Bit 7 - This bit is used to control the storage mode for received data. 1: receive data from the least significant bit. 0: receive data from the most significant bit."]
    #[inline(always)]
    pub fn rx_lsb_first(&mut self) -> crate::BitWriter<'_, CTR_SPEC, BIT_ORDER> {
        <crate::BitWriter<'_, CTR_SPEC, BIT_ORDER>>::new(self, 7)
    }
    #[doc = "Bit 8 - Reserved."]
    #[inline(always)]
    pub fn clk_en(&mut self) -> crate::BitWriter<'_, CTR_SPEC> {
        <crate::BitWriter<'_, CTR_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - This is the enable bit for I2C bus arbitration function."]
    #[inline(always)]
    pub fn arbitration_en(&mut self) -> crate::BitWriter<'_, CTR_SPEC> {
        <crate::BitWriter<'_, CTR_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - This register is used to reset the SCL_FSM."]
    #[inline(always)]
    pub fn fsm_rst(&mut self) -> crate::BitWriter<'_, CTR_SPEC> {
        <crate::BitWriter<'_, CTR_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - This register is used to control the REF_TICK."]
    #[inline(always)]
    pub fn ref_always_on(&mut self) -> crate::BitWriter<'_, CTR_SPEC, REF_ALWAYS_ON> {
        <crate::BitWriter<'_, CTR_SPEC, REF_ALWAYS_ON>>::new(self, 11)
    }
}
#[doc = "`CTR` register"]
pub struct CTR_SPEC;
unsafe impl crate::RegisterSpec for CTR_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0a0b;
}
