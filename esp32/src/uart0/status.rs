#[doc = "Register `STATUS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "This register stores the value of receiver's finite state machine. 0:RX_IDLE 1:RX_STRT 2:RX_DAT0 3:RX_DAT1 4:RX_DAT2 5:RX_DAT3 6:RX_DAT4 7:RX_DAT5 8:RX_DAT6 9:RX_DAT7 10:RX_PRTY 11:RX_STP1 12:RX_STP2 13:RX_DL1\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ST_URX_OUT {
    #[doc = "0: RX_IDLE."]
    Idle   = 0,
    #[doc = "1: RX_STRT."]
    Start  = 1,
    #[doc = "2: RX_DAT0."]
    Data0  = 2,
    #[doc = "3: RX_DAT1."]
    Data1  = 3,
    #[doc = "4: RX_DAT2."]
    Data2  = 4,
    #[doc = "5: RX_DAT3."]
    Data3  = 5,
    #[doc = "6: RX_DAT4."]
    Data4  = 6,
    #[doc = "7: RX_DAT5."]
    Data5  = 7,
    #[doc = "8: RX_DAT6."]
    Data6  = 8,
    #[doc = "9: RX_DAT7."]
    Data7  = 9,
    #[doc = "10: RX_PRTY."]
    Parity = 10,
    #[doc = "11: RX_STP1."]
    Stop1  = 11,
    #[doc = "12: RX_STP2."]
    Stop2  = 12,
    #[doc = "13: RX_DL1."]
    Delay1 = 13,
}
impl From<ST_URX_OUT> for u8 {
    #[inline(always)]
    fn from(variant: ST_URX_OUT) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for ST_URX_OUT {
    type Ux = u8;
}
impl crate::IsEnum for ST_URX_OUT {}
impl crate::FieldReader<ST_URX_OUT> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<ST_URX_OUT> {
        match self.bits {
            0 => Some(ST_URX_OUT::Idle),
            1 => Some(ST_URX_OUT::Start),
            2 => Some(ST_URX_OUT::Data0),
            3 => Some(ST_URX_OUT::Data1),
            4 => Some(ST_URX_OUT::Data2),
            5 => Some(ST_URX_OUT::Data3),
            6 => Some(ST_URX_OUT::Data4),
            7 => Some(ST_URX_OUT::Data5),
            8 => Some(ST_URX_OUT::Data6),
            9 => Some(ST_URX_OUT::Data7),
            10 => Some(ST_URX_OUT::Parity),
            11 => Some(ST_URX_OUT::Stop1),
            12 => Some(ST_URX_OUT::Stop2),
            13 => Some(ST_URX_OUT::Delay1),
            _ => None,
        }
    }
    #[doc = "RX_IDLE."]
    #[inline(always)]
    pub fn is_idle(&self) -> bool {
        *self == ST_URX_OUT::Idle
    }
    #[doc = "RX_STRT."]
    #[inline(always)]
    pub fn is_start(&self) -> bool {
        *self == ST_URX_OUT::Start
    }
    #[doc = "RX_DAT0."]
    #[inline(always)]
    pub fn is_data0(&self) -> bool {
        *self == ST_URX_OUT::Data0
    }
    #[doc = "RX_DAT1."]
    #[inline(always)]
    pub fn is_data1(&self) -> bool {
        *self == ST_URX_OUT::Data1
    }
    #[doc = "RX_DAT2."]
    #[inline(always)]
    pub fn is_data2(&self) -> bool {
        *self == ST_URX_OUT::Data2
    }
    #[doc = "RX_DAT3."]
    #[inline(always)]
    pub fn is_data3(&self) -> bool {
        *self == ST_URX_OUT::Data3
    }
    #[doc = "RX_DAT4."]
    #[inline(always)]
    pub fn is_data4(&self) -> bool {
        *self == ST_URX_OUT::Data4
    }
    #[doc = "RX_DAT5."]
    #[inline(always)]
    pub fn is_data5(&self) -> bool {
        *self == ST_URX_OUT::Data5
    }
    #[doc = "RX_DAT6."]
    #[inline(always)]
    pub fn is_data6(&self) -> bool {
        *self == ST_URX_OUT::Data6
    }
    #[doc = "RX_DAT7."]
    #[inline(always)]
    pub fn is_data7(&self) -> bool {
        *self == ST_URX_OUT::Data7
    }
    #[doc = "RX_PRTY."]
    #[inline(always)]
    pub fn is_parity(&self) -> bool {
        *self == ST_URX_OUT::Parity
    }
    #[doc = "RX_STP1."]
    #[inline(always)]
    pub fn is_stop1(&self) -> bool {
        *self == ST_URX_OUT::Stop1
    }
    #[doc = "RX_STP2."]
    #[inline(always)]
    pub fn is_stop2(&self) -> bool {
        *self == ST_URX_OUT::Stop2
    }
    #[doc = "RX_DL1."]
    #[inline(always)]
    pub fn is_delay1(&self) -> bool {
        *self == ST_URX_OUT::Delay1
    }
}
#[doc = "This register stores the value of transmitter's finite state machine. 0:TX_IDLE 1:TX_STRT 2:TX_DAT0 3:TX_DAT1 4:TX_DAT2 5:TX_DAT3 6:TX_DAT4 7:TX_DAT5 8:TX_DAT6 9:TX_DAT7 10:TX_PRTY 11:TX_STP1 12:TX_STP2 13:TX_DL0 14:TX_DL1\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ST_UTX_OUT {
    #[doc = "0: TX_IDLE."]
    Idle   = 0,
    #[doc = "1: TX_STRT."]
    Start  = 1,
    #[doc = "2: TX_DAT0."]
    Data0  = 2,
    #[doc = "3: TX_DAT1."]
    Data1  = 3,
    #[doc = "4: TX_DAT2."]
    Data2  = 4,
    #[doc = "5: TX_DAT3."]
    Data3  = 5,
    #[doc = "6: TX_DAT4."]
    Data4  = 6,
    #[doc = "7: TX_DAT5."]
    Data5  = 7,
    #[doc = "8: TX_DAT6."]
    Data6  = 8,
    #[doc = "9: TX_DAT7."]
    Data7  = 9,
    #[doc = "10: TX_PRTY."]
    Parity = 10,
    #[doc = "11: TX_STP1."]
    Stop1  = 11,
    #[doc = "12: TX_STP2."]
    Stop2  = 12,
    #[doc = "13: TX_DL0."]
    Delay0 = 13,
    #[doc = "14: TX_DL1."]
    Delay1 = 14,
}
impl From<ST_UTX_OUT> for u8 {
    #[inline(always)]
    fn from(variant: ST_UTX_OUT) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for ST_UTX_OUT {
    type Ux = u8;
}
impl crate::IsEnum for ST_UTX_OUT {}
impl crate::FieldReader<ST_UTX_OUT> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<ST_UTX_OUT> {
        match self.bits {
            0 => Some(ST_UTX_OUT::Idle),
            1 => Some(ST_UTX_OUT::Start),
            2 => Some(ST_UTX_OUT::Data0),
            3 => Some(ST_UTX_OUT::Data1),
            4 => Some(ST_UTX_OUT::Data2),
            5 => Some(ST_UTX_OUT::Data3),
            6 => Some(ST_UTX_OUT::Data4),
            7 => Some(ST_UTX_OUT::Data5),
            8 => Some(ST_UTX_OUT::Data6),
            9 => Some(ST_UTX_OUT::Data7),
            10 => Some(ST_UTX_OUT::Parity),
            11 => Some(ST_UTX_OUT::Stop1),
            12 => Some(ST_UTX_OUT::Stop2),
            13 => Some(ST_UTX_OUT::Delay0),
            14 => Some(ST_UTX_OUT::Delay1),
            _ => None,
        }
    }
    #[doc = "TX_IDLE."]
    #[inline(always)]
    pub fn is_idle(&self) -> bool {
        *self == ST_UTX_OUT::Idle
    }
    #[doc = "TX_STRT."]
    #[inline(always)]
    pub fn is_start(&self) -> bool {
        *self == ST_UTX_OUT::Start
    }
    #[doc = "TX_DAT0."]
    #[inline(always)]
    pub fn is_data0(&self) -> bool {
        *self == ST_UTX_OUT::Data0
    }
    #[doc = "TX_DAT1."]
    #[inline(always)]
    pub fn is_data1(&self) -> bool {
        *self == ST_UTX_OUT::Data1
    }
    #[doc = "TX_DAT2."]
    #[inline(always)]
    pub fn is_data2(&self) -> bool {
        *self == ST_UTX_OUT::Data2
    }
    #[doc = "TX_DAT3."]
    #[inline(always)]
    pub fn is_data3(&self) -> bool {
        *self == ST_UTX_OUT::Data3
    }
    #[doc = "TX_DAT4."]
    #[inline(always)]
    pub fn is_data4(&self) -> bool {
        *self == ST_UTX_OUT::Data4
    }
    #[doc = "TX_DAT5."]
    #[inline(always)]
    pub fn is_data5(&self) -> bool {
        *self == ST_UTX_OUT::Data5
    }
    #[doc = "TX_DAT6."]
    #[inline(always)]
    pub fn is_data6(&self) -> bool {
        *self == ST_UTX_OUT::Data6
    }
    #[doc = "TX_DAT7."]
    #[inline(always)]
    pub fn is_data7(&self) -> bool {
        *self == ST_UTX_OUT::Data7
    }
    #[doc = "TX_PRTY."]
    #[inline(always)]
    pub fn is_parity(&self) -> bool {
        *self == ST_UTX_OUT::Parity
    }
    #[doc = "TX_STP1."]
    #[inline(always)]
    pub fn is_stop1(&self) -> bool {
        *self == ST_UTX_OUT::Stop1
    }
    #[doc = "TX_STP2."]
    #[inline(always)]
    pub fn is_stop2(&self) -> bool {
        *self == ST_UTX_OUT::Stop2
    }
    #[doc = "TX_DL0."]
    #[inline(always)]
    pub fn is_delay0(&self) -> bool {
        *self == ST_UTX_OUT::Delay0
    }
    #[doc = "TX_DL1."]
    #[inline(always)]
    pub fn is_delay1(&self) -> bool {
        *self == ST_UTX_OUT::Delay1
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:7 - (rx_mem_cnt rxfifo_cnt) stores the byte num of valid datas in receiver's fifo. rx_mem_cnt register stores the 3 most significant bits rxfifo_cnt stores the 8 least significant bits."]
    #[inline(always)]
    pub fn rxfifo_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:11 - This register stores the value of receiver's finite state machine. 0:RX_IDLE 1:RX_STRT 2:RX_DAT0 3:RX_DAT1 4:RX_DAT2 5:RX_DAT3 6:RX_DAT4 7:RX_DAT5 8:RX_DAT6 9:RX_DAT7 10:RX_PRTY 11:RX_STP1 12:RX_STP2 13:RX_DL1"]
    #[inline(always)]
    pub fn st_urx_out(&self) -> crate::FieldReader<ST_URX_OUT> {
        <crate::FieldReader<ST_URX_OUT>>::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bit 13 - This register stores the level value of the internal uart dsr signal."]
    #[inline(always)]
    pub fn dsrn(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - This register stores the level value of the internal uart cts signal."]
    #[inline(always)]
    pub fn ctsn(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - This register stores the level value of the internal uart rxd signal."]
    #[inline(always)]
    pub fn rxd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bits 16:23 - (tx_mem_cnt txfifo_cnt) stores the byte num of valid datas in transmitter's fifo.tx_mem_cnt stores the 3 most significant bits txfifo_cnt stores the 8 least significant bits."]
    #[inline(always)]
    pub fn txfifo_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:27 - This register stores the value of transmitter's finite state machine. 0:TX_IDLE 1:TX_STRT 2:TX_DAT0 3:TX_DAT1 4:TX_DAT2 5:TX_DAT3 6:TX_DAT4 7:TX_DAT5 8:TX_DAT6 9:TX_DAT7 10:TX_PRTY 11:TX_STP1 12:TX_STP2 13:TX_DL0 14:TX_DL1"]
    #[inline(always)]
    pub fn st_utx_out(&self) -> crate::FieldReader<ST_UTX_OUT> {
        <crate::FieldReader<ST_UTX_OUT>>::new(((self.bits >> 24) & 0x0f) as u8)
    }
    #[doc = "Bit 29 - The register represent the level value of the internal uart dsr signal."]
    #[inline(always)]
    pub fn dtrn(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - This register represent the level value of the internal uart cts signal."]
    #[inline(always)]
    pub fn rtsn(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - This register represent the level value of the internal uart rxd signal."]
    #[inline(always)]
    pub fn txd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
#[doc = "`STATUS` register"]
pub struct STATUS_SPEC;
unsafe impl crate::RegisterSpec for STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
