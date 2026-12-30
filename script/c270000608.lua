--Zerg Hydralisk Den
--Zerg Hydralisk Den
--scripted by Zedja
local SET_ZERG=0xe06
local COUNTER_EVOLUTION=0xe06
local CARD_HYDRALISK=270000603
local s,id=GetID()
function s.initial_effect(c)
	c:EnableCounterPermit(COUNTER_EVOLUTION)
	c:SetCounterLimit(COUNTER_EVOLUTION,5)
	--Activate
	local e0=Effect.CreateEffect(c)
	e0:SetType(EFFECT_TYPE_ACTIVATE)
	e0:SetCode(EVENT_FREE_CHAIN)
	c:RegisterEffect(e0)
	--Each time a "Zerg" Fusion Monster(s) is Special Summoned to your field, place 1 Evolution Counter on this card
	local e1=Effect.CreateEffect(c)
	e1:SetType(EFFECT_TYPE_FIELD+EFFECT_TYPE_CONTINUOUS)
	e1:SetCode(EVENT_SPSUMMON_SUCCESS)
	e1:SetRange(LOCATION_SZONE)
	e1:SetOperation(s.ctop)
	c:RegisterEffect(e1)
	--"Zerg Hydralisk" gains effects, based on the number of Evolution Counters: the steps are in its own script
end
s.listed_names={CARD_HYDRALISK}
s.listed_series={SET_ZERG}
s.counter_place_list={COUNTER_EVOLUTION}
function s.ctfilter(c,tp)
	return c:IsFaceup() and c:IsSetCard(SET_ZERG) and c:IsFusionMonster() and c:IsControler(tp)
end
function s.ctop(e,tp,eg,ep,ev,re,r,rp)
	if eg:IsExists(s.ctfilter,1,nil,tp) then
		e:GetHandler():AddCounter(COUNTER_EVOLUTION,1)
	end
end
