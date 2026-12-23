#[doc = "Register `STATUS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Command FSM states. 0: Idle; 1: Send init sequence; 2: Send cmd start bit; 3: Send cmd tx bit; 4: Send cmd index + arg; 5: Send cmd crc7; 6: Send cmd end bit; 7: Receive resp start bit; 8: Receive resp IRQ response; 9: Receive resp tx bit; 10: Receive resp cmd idx; 11: Receive resp data; 12: Receive resp crc7; 13: Receive resp end bit; 14: Cmd path wait NCC; 15: Wait, cmd-to-response turnaround.\n\nValue on reset: 1"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum COMMAND_FSM_STATES {
    #[doc = "0: Idle."]
    Idle                = 0,
    #[doc = "1: Send init sequence."]
    SendInitSequence    = 1,
    #[doc = "2: Send command start bit."]
    SendCmdStartBit     = 2,
    #[doc = "3: Send command TX bit."]
    SendCmdTxBit        = 3,
    #[doc = "4: Send command index and argument."]
    SendCmdIndexArg     = 4,
    #[doc = "5: Send command CRC7."]
    SendCmdCrc7         = 5,
    #[doc = "6: Send command end bit."]
    SendCmdEndBit       = 6,
    #[doc = "7: Receive response start bit."]
    ReceiveRespStartBit = 7,
    #[doc = "8: Receive IRQ response."]
    ReceiveRespIrq      = 8,
    #[doc = "9: Receive response TX bit."]
    ReceiveRespTxBit    = 9,
    #[doc = "10: Receive response command index."]
    ReceiveRespCmdIdx   = 10,
    #[doc = "11: Receive response data."]
    ReceiveRespData     = 11,
    #[doc = "12: Receive response CRC7."]
    ReceiveRespCrc7     = 12,
    #[doc = "13: Receive response end bit."]
    ReceiveRespEndBit   = 13,
    #[doc = "14: Command path wait NCC."]
    CmdPathWaitNcc      = 14,
    #[doc = "15: Wait command-to-response turnaround."]
    WaitTurnaround      = 15,
}
impl From<COMMAND_FSM_STATES> for u8 {
    #[inline(always)]
    fn from(variant: COMMAND_FSM_STATES) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for COMMAND_FSM_STATES {
    type Ux = u8;
}
impl crate::IsEnum for COMMAND_FSM_STATES {}
impl crate::FieldReader<COMMAND_FSM_STATES> {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> COMMAND_FSM_STATES {
        match self.bits {
            0 => COMMAND_FSM_STATES::Idle,
            1 => COMMAND_FSM_STATES::SendInitSequence,
            2 => COMMAND_FSM_STATES::SendCmdStartBit,
            3 => COMMAND_FSM_STATES::SendCmdTxBit,
            4 => COMMAND_FSM_STATES::SendCmdIndexArg,
            5 => COMMAND_FSM_STATES::SendCmdCrc7,
            6 => COMMAND_FSM_STATES::SendCmdEndBit,
            7 => COMMAND_FSM_STATES::ReceiveRespStartBit,
            8 => COMMAND_FSM_STATES::ReceiveRespIrq,
            9 => COMMAND_FSM_STATES::ReceiveRespTxBit,
            10 => COMMAND_FSM_STATES::ReceiveRespCmdIdx,
            11 => COMMAND_FSM_STATES::ReceiveRespData,
            12 => COMMAND_FSM_STATES::ReceiveRespCrc7,
            13 => COMMAND_FSM_STATES::ReceiveRespEndBit,
            14 => COMMAND_FSM_STATES::CmdPathWaitNcc,
            15 => COMMAND_FSM_STATES::WaitTurnaround,
            _ => unreachable!(),
        }
    }
    #[doc = "Idle."]
    #[inline(always)]
    pub fn is_idle(&self) -> bool {
        *self == COMMAND_FSM_STATES::Idle
    }
    #[doc = "Send init sequence."]
    #[inline(always)]
    pub fn is_send_init_sequence(&self) -> bool {
        *self == COMMAND_FSM_STATES::SendInitSequence
    }
    #[doc = "Send command start bit."]
    #[inline(always)]
    pub fn is_send_cmd_start_bit(&self) -> bool {
        *self == COMMAND_FSM_STATES::SendCmdStartBit
    }
    #[doc = "Send command TX bit."]
    #[inline(always)]
    pub fn is_send_cmd_tx_bit(&self) -> bool {
        *self == COMMAND_FSM_STATES::SendCmdTxBit
    }
    #[doc = "Send command index and argument."]
    #[inline(always)]
    pub fn is_send_cmd_index_arg(&self) -> bool {
        *self == COMMAND_FSM_STATES::SendCmdIndexArg
    }
    #[doc = "Send command CRC7."]
    #[inline(always)]
    pub fn is_send_cmd_crc7(&self) -> bool {
        *self == COMMAND_FSM_STATES::SendCmdCrc7
    }
    #[doc = "Send command end bit."]
    #[inline(always)]
    pub fn is_send_cmd_end_bit(&self) -> bool {
        *self == COMMAND_FSM_STATES::SendCmdEndBit
    }
    #[doc = "Receive response start bit."]
    #[inline(always)]
    pub fn is_receive_resp_start_bit(&self) -> bool {
        *self == COMMAND_FSM_STATES::ReceiveRespStartBit
    }
    #[doc = "Receive IRQ response."]
    #[inline(always)]
    pub fn is_receive_resp_irq(&self) -> bool {
        *self == COMMAND_FSM_STATES::ReceiveRespIrq
    }
    #[doc = "Receive response TX bit."]
    #[inline(always)]
    pub fn is_receive_resp_tx_bit(&self) -> bool {
        *self == COMMAND_FSM_STATES::ReceiveRespTxBit
    }
    #[doc = "Receive response command index."]
    #[inline(always)]
    pub fn is_receive_resp_cmd_idx(&self) -> bool {
        *self == COMMAND_FSM_STATES::ReceiveRespCmdIdx
    }
    #[doc = "Receive response data."]
    #[inline(always)]
    pub fn is_receive_resp_data(&self) -> bool {
        *self == COMMAND_FSM_STATES::ReceiveRespData
    }
    #[doc = "Receive response CRC7."]
    #[inline(always)]
    pub fn is_receive_resp_crc7(&self) -> bool {
        *self == COMMAND_FSM_STATES::ReceiveRespCrc7
    }
    #[doc = "Receive response end bit."]
    #[inline(always)]
    pub fn is_receive_resp_end_bit(&self) -> bool {
        *self == COMMAND_FSM_STATES::ReceiveRespEndBit
    }
    #[doc = "Command path wait NCC."]
    #[inline(always)]
    pub fn is_cmd_path_wait_ncc(&self) -> bool {
        *self == COMMAND_FSM_STATES::CmdPathWaitNcc
    }
    #[doc = "Wait command-to-response turnaround."]
    #[inline(always)]
    pub fn is_wait_turnaround(&self) -> bool {
        *self == COMMAND_FSM_STATES::WaitTurnaround
    }
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - FIFO reached Receive watermark level, not qualified with data transfer."]
    #[inline(always)]
    pub fn fifo_rx_watermark(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - FIFO reached Transmit watermark level, not qualified with data transfer."]
    #[inline(always)]
    pub fn fifo_tx_watermark(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - FIFO is empty status."]
    #[inline(always)]
    pub fn fifo_empty(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - FIFO is full status."]
    #[inline(always)]
    pub fn fifo_full(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:7 - Command FSM states. 0: Idle; 1: Send init sequence; 2: Send cmd start bit; 3: Send cmd tx bit; 4: Send cmd index + arg; 5: Send cmd crc7; 6: Send cmd end bit; 7: Receive resp start bit; 8: Receive resp IRQ response; 9: Receive resp tx bit; 10: Receive resp cmd idx; 11: Receive resp data; 12: Receive resp crc7; 13: Receive resp end bit; 14: Cmd path wait NCC; 15: Wait, cmd-to-response turnaround."]
    #[inline(always)]
    pub fn command_fsm_states(&self) -> crate::FieldReader<COMMAND_FSM_STATES> {
        <crate::FieldReader<COMMAND_FSM_STATES>>::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bit 8 - Raw selected sdhost_card_data\\[3\\], checks whether card is present. 0: card not present; 1: card present."]
    #[inline(always)]
    pub fn data_3_status(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - Inverted version of raw selected sdhost_card_data\\[0\\]. 0: Card data not busy; 1: Card data busy."]
    #[inline(always)]
    pub fn data_busy(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - Data transmit or receive state-machine is busy."]
    #[inline(always)]
    pub fn data_state_mc_busy(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bits 11:16 - Index of previous response, including any auto-stop sent by core."]
    #[inline(always)]
    pub fn response_index(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 11) & 0x3f) as u8)
    }
    #[doc = "Bits 17:29 - FIFO count, number of filled locations in FIFO."]
    #[inline(always)]
    pub fn fifo_count(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 17) & 0x1fff) as u16)
    }
}
#[doc = "`STATUS` register"]
pub struct STATUS_SPEC;
unsafe impl crate::RegisterSpec for STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
    const RESET_VALUE: u32 = 0x0716;
}
