#[doc = "Register `RX_STATUS_RX_SETTINGS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RX_STATUS_RX_SETTINGS` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
#[doc = "Receive buffer timestamp option. This register should be modified only when SETTINGS\\[ENA\\]=0. 0b0 - RTS_END - Timestamp of received frame in RX FIFO is captured in last bit of EOF field. 0b1 - RTS_BEG - Timestamp of received frame in RX FIFO is captured in SOF field.\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RTSOP {
    #[doc = "0: Capture RX timestamp at the last bit of the EOF field (RTS_END)."]
    Eof = 0,
    #[doc = "1: Capture RX timestamp at the SOF field (RTS_BEG)."]
    Sof = 1,
}
impl From<RTSOP> for bool {
    #[inline(always)]
    fn from(variant: RTSOP) -> Self {
        variant as u8 != 0
    }
}
impl crate::BitReader<RTSOP> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> RTSOP {
        match self.bits {
            false => RTSOP::Eof,
            true => RTSOP::Sof,
        }
    }
    #[doc = "Capture RX timestamp at the last bit of the EOF field (RTS_END)."]
    #[inline(always)]
    pub fn is_eof(&self) -> bool {
        *self == RTSOP::Eof
    }
    #[doc = "Capture RX timestamp at the SOF field (RTS_BEG)."]
    #[inline(always)]
    pub fn is_sof(&self) -> bool {
        *self == RTSOP::Sof
    }
}
impl<'a, REG> crate::BitWriter<'a, REG, RTSOP>
where
    REG: crate::RegisterSpec,
{
    #[doc = "Capture RX timestamp at the last bit of the EOF field (RTS_END)."]
    #[inline(always)]
    pub fn eof(self) -> &'a mut REG::W {
        self.variant(RTSOP::Eof)
    }
    #[doc = "Capture RX timestamp at the SOF field (RTS_BEG)."]
    #[inline(always)]
    pub fn sof(self) -> &'a mut REG::W {
        self.variant(RTSOP::Sof)
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Represents whether or not the RX buffer is empty. RX buffer is empty. There is no CAN Frame stored in it. 0: not empty 1: empty"]
    #[inline(always)]
    pub fn rxe(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Represents whether or not the RX buffer is full. RX buffer is full, all memory words of RX buffer are occupied. 0: not full 1: full"]
    #[inline(always)]
    pub fn rxf(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Represents the number of received frame in RX buffer. RX Buffer middle of frame. When RXMOF = 1, next read from RX_DATA register will return other than first word (FRAME_FORMAT_W) of CAN frame."]
    #[inline(always)]
    pub fn rxmof(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bits 4:14 - RX buffer frame count. Number of CAN frames stored in RX buffer."]
    #[inline(always)]
    pub fn rxfrc(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 4) & 0x07ff) as u16)
    }
    #[doc = "Bit 16 - Receive buffer timestamp option. This register should be modified only when SETTINGS\\[ENA\\]=0. 0b0 - RTS_END - Timestamp of received frame in RX FIFO is captured in last bit of EOF field. 0b1 - RTS_BEG - Timestamp of received frame in RX FIFO is captured in SOF field."]
    #[inline(always)]
    pub fn rtsop(&self) -> crate::BitReader<RTSOP> {
        <crate::BitReader<RTSOP>>::new(((self.bits >> 16) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 16 - Receive buffer timestamp option. This register should be modified only when SETTINGS\\[ENA\\]=0. 0b0 - RTS_END - Timestamp of received frame in RX FIFO is captured in last bit of EOF field. 0b1 - RTS_BEG - Timestamp of received frame in RX FIFO is captured in SOF field."]
    #[inline(always)]
    pub fn rtsop(&mut self) -> crate::BitWriter<'_, RX_STATUS_RX_SETTINGS_SPEC, RTSOP> {
        <crate::BitWriter<'_, RX_STATUS_RX_SETTINGS_SPEC, RTSOP>>::new(self, 16)
    }
}
#[doc = "`RX_STATUS_RX_SETTINGS` register"]
pub struct RX_STATUS_RX_SETTINGS_SPEC;
unsafe impl crate::RegisterSpec for RX_STATUS_RX_SETTINGS_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x01;
}
