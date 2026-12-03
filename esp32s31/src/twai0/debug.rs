#[doc = "Register `DEBUG` reader"]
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
    #[doc = "Bits 0:2 - Actual stuff count modulo 8 as definned in ISO FD protocol. Stuff count is erased in the beginning of CAN frame and increased by one with each stuff bit until Stuff count field in ISO FD frame. Then it stays fixed until the beginning of next frame. In non-ISO FD or normal CAN stuff bits are counted until the end of a frame. Note that this field is NOT gray encoded as defined in ISO FD standard. Stuff count is calculated only as long as controller is transceiving on the bus. During the reception this value remains fixed!"]
    #[inline(always)]
    pub fn stuff_count(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 3:5 - Actual de-stuff count modulo 8 as defined in ISO FD protocol. De-Stuff count is erased in the beginning of the frame and increased by one with each de-stuffed bit until Stuff count field in ISO FD Frame. Then it stays fixed until beginning of next frame. In non-ISO FD or normal CAN de-stuff bits are counted until the end of the frame. Note that this field is NOT grey encoded as defined in ISO FD standard. De-stuff count is calculated in both. Transceiver as well as receiver."]
    #[inline(always)]
    pub fn destuff_count(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 7) as u8)
    }
    #[doc = "Bit 6 - Protocol control state machine is in Arbitration field."]
    #[inline(always)]
    pub fn pc_arb(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Protocol control state machine is in Control field."]
    #[inline(always)]
    pub fn pc_con(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Protocol control state machine is in Data field."]
    #[inline(always)]
    pub fn pc_dat(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Protocol control state machine is in Stuff Count field."]
    #[inline(always)]
    pub fn pc_stc(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Protocol control state machine is in CRC field."]
    #[inline(always)]
    pub fn pc_crc(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - Protocol control state machine is in CRC Delimiter field."]
    #[inline(always)]
    pub fn pc_crcd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - Protocol control state machine is in ACK field."]
    #[inline(always)]
    pub fn pc_ack(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - Protocol control state machine is in ACK Delimiter field."]
    #[inline(always)]
    pub fn pc_ackd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - Protocol control state machine is in End of file field."]
    #[inline(always)]
    pub fn pc_eof(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - Protocol control state machine is in Intermission field."]
    #[inline(always)]
    pub fn pc_int(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - Protocol control state machine is in Suspend transmission field."]
    #[inline(always)]
    pub fn pc_susp(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Protocol control state machine is in Overload field."]
    #[inline(always)]
    pub fn pc_ovr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Protocol control state machine is in Start of frame field."]
    #[inline(always)]
    pub fn pc_sof(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
}
#[doc = "`DEBUG` register"]
pub struct DEBUG_SPEC;
unsafe impl crate::RegisterSpec for DEBUG_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
