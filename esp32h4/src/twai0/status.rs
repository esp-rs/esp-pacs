#[doc = "Register `STATUS` reader"]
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
    #[doc = "Bit 0 - RX buffer not empty. This bit is 1 when least one frame is stored in RX buffer. 0: empty 1: not empty"]
    #[inline(always)]
    pub fn rxne(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Data Overrun flag. This bit is set when frame was dropped due to lack of space in RX buffer. This bit can be cleared by COMMAND\\[RRB\\]. 0: not overrun 1: overrun"]
    #[inline(always)]
    pub fn dor(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - TXT buffers status. This bit is set if at least one TXT buffer is in \"Empty\" state. 0: not full 1: full"]
    #[inline(always)]
    pub fn txnf(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Error frame is being transmitted at the moment. 0: not being transmitted 1: being transmitted"]
    #[inline(always)]
    pub fn eft(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - CTU CAN FD is receiver of CAN Frame. 0: not receiving 1: receiving"]
    #[inline(always)]
    pub fn rxs(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - CTU CAN FD is transmitter of CAN Frame. 0: not transmitting 1: transmitting"]
    #[inline(always)]
    pub fn txs(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - TX Error counter (TEC) or RX Error counter (REC) is equal to, or higher than Error warning limit (EWL). 0: not reached 1: reached"]
    #[inline(always)]
    pub fn ewl(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Bus is idle (no frame is being transmitted/received) or CTU CAN FD is bus-off. 0: active 1: not active"]
    #[inline(always)]
    pub fn idle(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Protocol exception status (flag). Set when Protocol exception occurs. Cleared by writing COMMAND\\[CPEXS\\]=1."]
    #[inline(always)]
    pub fn pexs(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Set when parity error is detected during read of CAN frame from RX Buffer via RX_DATA register."]
    #[inline(always)]
    pub fn rxpe(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - TXT Buffers Parity Error flag. Set When Parity Error is detected in a TXT Buffer during transmission from this Buffer."]
    #[inline(always)]
    pub fn txpe(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - TXT Buffer double parity error. Set in TXT Buffer Backup mode when parity error is detected in \"backup\" TXT Buffer."]
    #[inline(always)]
    pub fn txdpe(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 16 - Support of Traffic counters. When this bit is 1, Traffic counters are present."]
    #[inline(always)]
    pub fn stcnt(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Support of Test Registers for memory testability. When this bit is 1, Test Registers are present."]
    #[inline(always)]
    pub fn strgs(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Support of Parity protection on each word of TXT Buffer RAM and RX Buffer RAM."]
    #[inline(always)]
    pub fn sprt(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
}
#[doc = "`STATUS` register"]
pub struct STATUS_SPEC;
unsafe impl crate::RegisterSpec for STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
    const RESET_VALUE: u32 = 0x0007_0084;
}
