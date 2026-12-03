#[doc = "Register `SR` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Represents the received ACK value in Master mode or Slave mode.\\\\ 0: ACK\\\\ 1: NACK\\\\"]
    #[inline(always)]
    pub fn resp_rec(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Represents the transfer direction in Slave mode.\\\\ 0: Master writes to slave\\\\ 1: Master reads from slave\\\\"]
    #[inline(always)]
    pub fn slave_rw(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 3 - Represents whether the I2C controller loses control of SCL line.\\\\ 0: No arbitration lost\\\\ 1: Arbitration lost\\\\"]
    #[inline(always)]
    pub fn arb_lost(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Represents the I2C bus state.\\\\ 0: The I2C bus is in idle state\\\\ 1: The I2C bus is busy transferring data\\\\"]
    #[inline(always)]
    pub fn bus_busy(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Represents whether the address sent by the master is equal to the address of the slave.\\\\ Valid only when the module is configured as an I2C Slave.\\\\ 0: Not equal\\\\ 1: Equal\\\\"]
    #[inline(always)]
    pub fn slave_addressed(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bits 8:13 - Represents the number of data bytes received in RAM."]
    #[inline(always)]
    pub fn rxfifo_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x3f) as u8)
    }
    #[doc = "Bits 14:15 - Represents the cause of SCL clocking stretching in Slave mode.\\\\ 0: Stretching SCL low when the master starts to read data.\\\\ 1: Stretching SCL low when I2C TX FIFO is empty in Slave mode.\\\\ 2: Stretching SCL low when I2C RX FIFO is full in Slave mode."]
    #[inline(always)]
    pub fn stretch_cause(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 3) as u8)
    }
    #[doc = "Bits 18:23 - Represents the number of data bytes to be sent."]
    #[inline(always)]
    pub fn txfifo_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 0x3f) as u8)
    }
    #[doc = "Bits 24:26 - Represents the states of the I2C module state machine.\\\\ 0: Idle\\\\ 1: Address shift\\\\ 2: ACK address\\\\ 3: Rx data\\\\ 4: Tx data\\\\ 5: Send ACK\\\\ 6: Wait ACK \\\\"]
    #[inline(always)]
    pub fn scl_main_state_last(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 7) as u8)
    }
    #[doc = "Bits 28:30 - Represents the states of the state machine used to produce SCL.\\\\ 0: Idle\\\\ 1: Start\\\\ 2: Negative edge\\\\ 3: Low\\\\ 4: Positive edge\\\\ 5: High\\\\ 6: Stop \\\\"]
    #[inline(always)]
    pub fn scl_state_last(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 28) & 7) as u8)
    }
}
#[doc = "`SR` register"]
pub struct SR_SPEC;
unsafe impl crate::RegisterSpec for SR_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
    const RESET_VALUE: u32 = 0xc000;
}
